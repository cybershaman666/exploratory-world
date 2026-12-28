use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use ew_storage::{ContentBlockRecord, Database, MediaAssetRecord};
use gtk4::prelude::*;
use webkit6::prelude::WebViewExt as _;

#[derive(Clone)]
pub struct ContentRenderer {
    root: gtk4::Box,
    title: gtk4::Label,
    body: gtk4::Box,
    database: Rc<Database>,
    history: Rc<RefCell<Vec<String>>>,
    on_exit: Option<Rc<dyn Fn()>>,
}

impl ContentRenderer {
    pub fn new(database: Rc<Database>) -> Self {
        let root = gtk4::Box::new(gtk4::Orientation::Vertical, 8);
        root.set_visible(false);
        root.set_hexpand(true);
        root.set_vexpand(true);

        let back_button = gtk4::Button::with_label("← Zpět");
        back_button.set_halign(gtk4::Align::Start);
        root.append(&back_button);
        let title = gtk4::Label::new(None);
        title.set_xalign(0.0);
        title.set_wrap(true);
        title.add_css_class("title-2");
        root.append(&title);

        let body = gtk4::Box::new(gtk4::Orientation::Vertical, 12);
        body.set_margin_top(8);
        body.set_margin_bottom(8);
        body.set_margin_start(8);
        body.set_margin_end(8);
        let scrolled = gtk4::ScrolledWindow::new();
        scrolled.set_hexpand(true);
        scrolled.set_vexpand(true);
        scrolled.set_child(Some(&body));
        root.append(&scrolled);

        let renderer = Self {
            root,
            title,
            body,
            database,
            history: Rc::new(RefCell::new(Vec::new())),
            on_exit: None,
        };
        let back_renderer = renderer.clone();
        back_button.connect_clicked(move |_| back_renderer.back());
        renderer
    }

    pub fn widget(&self) -> &gtk4::Box {
        &self.root
    }

    pub fn set_on_exit(&mut self, on_exit: Rc<dyn Fn()>) {
        self.on_exit = Some(on_exit);
    }

    pub fn open_root(&self, entity_id: &str) {
        self.history.borrow_mut().clear();
        self.show_entity(entity_id);
    }

    pub fn show_entity(&self, entity_id: &str) {
        self.root.set_visible(true);
        match self.database.document_for_entity(entity_id) {
            Ok(Some(document)) => self.render_document(
                &document.document.entity_id,
                document.blocks,
                &document.document.title,
            ),
            Ok(None) => self.render_entity_fallback(entity_id),
            Err(error) => self.show_error(&format!("Dokument se nepodařilo načíst: {error}")),
        }
    }

    fn render_document(&self, entity_id: &str, blocks: Vec<ContentBlockRecord>, title: &str) {
        self.title.set_text(title);
        clear_box(&self.body);
        for block in blocks {
            self.render_block(&block, entity_id);
        }
    }

    fn render_entity_fallback(&self, entity_id: &str) {
        match self.database.entity_detail(entity_id) {
            Ok(Some(detail)) => {
                self.title.set_text(&detail.entity.label);
                clear_box(&self.body);
                self.add_label(&detail.entity.description, None);
                self.render_technical_specs(entity_id);
                self.render_related_entities(entity_id);
                let source = gtk4::LinkButton::with_label(&detail.source.url, "Otevřít zdroj");
                source.set_halign(gtk4::Align::Start);
                self.body.append(&source);
            }
            Ok(None) => self.show_error("Entita nebyla nalezena."),
            Err(error) => self.show_error(&format!("Entitu se nepodařilo načíst: {error}")),
        }
    }

    fn render_block(&self, block: &ContentBlockRecord, current_entity_id: &str) {
        match block.kind.as_str() {
            "heading" => {
                self.add_label(block.title.as_deref().unwrap_or(""), Some("title-1"));
            }
            "paragraph" | "quote" | "fact" => {
                self.add_label(block.body_text.as_deref().unwrap_or(""), None);
            }
            "technical_specs" => {
                if let Some(title) = &block.title {
                    self.add_label(title, Some("heading"));
                }
                if let Some(entity_id) = &block.entity_id {
                    self.render_technical_specs(entity_id);
                }
            }
            "map" | "route" => self.render_map_block(block, current_entity_id),
            "image" | "image_gallery" | "historical_image" => {
                if let Some(title) = &block.title {
                    self.add_label(title, Some("heading"));
                }
                if let Some(media) = &block.media {
                    self.render_image(media, current_entity_id);
                }
            }
            "video_embed" => {
                if let Some(title) = &block.title {
                    self.add_label(title, Some("heading"));
                }
                if let Some(media) = &block.media {
                    self.render_embedded_video(media);
                }
            }
            "video_local" => {
                if let Some(title) = &block.title {
                    self.add_label(title, Some("heading"));
                }
                if let Some(media) = &block.media {
                    self.render_video(media);
                }
            }
            "audio_local" | "audio_stream" => {
                if let Some(title) = &block.title {
                    self.add_label(title, Some("heading"));
                }
                if let Some(media) = &block.media {
                    self.render_audio(media);
                }
            }
            "related_entities" => {
                if let Some(title) = &block.title {
                    self.add_label(title, Some("heading"));
                }
                if let Some(entity_id) = &block.entity_id {
                    self.render_related_entities(entity_id);
                }
            }
            "entity_reference" | "person_profile" | "organization_profile" => {
                self.render_entity_reference(block, current_entity_id);
            }
            "diagram" | "technical_diagram" | "exploded_view" | "cross_section" => {
                self.render_visual_block(block, current_entity_id);
            }
            "component_list" => {
                if let Some(title) = &block.title {
                    self.add_label(title, Some("heading"));
                }
                if let Some(entity_id) = &block.entity_id {
                    self.render_related_entities(entity_id);
                }
            }
            "table" | "chart" | "timeline" => self.render_data_block(block),
            "source_credit" | "source_note" => {
                self.add_label(block.body_text.as_deref().unwrap_or(""), Some("dim-label"));
            }
            _ => {
                let mut text = String::new();
                if let Some(title) = &block.title {
                    text.push_str(title);
                }
                if let Some(body) = &block.body_text {
                    if !text.is_empty() {
                        text.push_str(": ");
                    }
                    text.push_str(body);
                }
                if text.is_empty() {
                    text = format!("Blok typu {} bude doplněn.", block.kind);
                }
                self.add_label(&text, Some("dim-label"));
            }
        }
    }

    fn render_visual_block(&self, block: &ContentBlockRecord, current_entity_id: &str) {
        if let Some(title) = &block.title {
            self.add_label(title, Some("heading"));
        }
        if let Some(media) = &block.media {
            match media.kind.as_str() {
                "image" => self.render_image(media, current_entity_id),
                "video" => self.render_video(media),
                "audio" => self.render_audio(media),
                _ => self.add_label(&media.title, Some("dim-label")),
            }
        } else {
            let text = block
                .body_text
                .clone()
                .unwrap_or_else(|| block.config_json.clone());
            self.add_label(&text, Some("dim-label"));
        }
        if let Some(entity_id) = &block.entity_id {
            self.add_entity_button(entity_id, "Otevřít entitu", current_entity_id);
        }
    }

    fn render_data_block(&self, block: &ContentBlockRecord) {
        if let Some(title) = &block.title {
            self.add_label(title, Some("heading"));
        }
        if let Some(body) = &block.body_text {
            self.add_label(body, None);
        }
        if block.config_json != "{}" {
            self.add_label(&block.config_json, Some("dim-label"));
        }
    }

    fn render_technical_specs(&self, entity_id: &str) {
        match self.database.entity_detail(entity_id) {
            Ok(Some(detail)) if !detail.attributes.is_empty() => {
                for attribute in detail.attributes {
                    let unit = attribute
                        .unit
                        .map(|unit| format!(" {unit}"))
                        .unwrap_or_default();
                    self.add_label(
                        &format!(
                            "{}: {}{} [{}]",
                            attribute.key,
                            attribute.value_text,
                            unit,
                            attribute.verification_status
                        ),
                        Some("dim-label"),
                    );
                }
            }
            _ => {
                self.add_label("Technické parametry nejsou k dispozici.", Some("dim-label"));
            }
        }
    }

    fn render_map_block(&self, block: &ContentBlockRecord, current_entity_id: &str) {
        let mut text = block.title.clone().unwrap_or_else(|| "Mapa".to_string());
        if let Some(entity_id) = &block.entity_id {
            if let Ok(Some(detail)) = self.database.entity_detail(entity_id) {
                text.push_str(&format!(" — {}", detail.entity.label));
            }
        }
        if let Ok(config) = serde_json::from_str::<serde_json::Value>(&block.config_json) {
            if let Some(note) = config.get("note").and_then(|value| value.as_str()) {
                text.push_str(&format!(" — {note}"));
            }
        }
        self.add_label(&text, Some("dim-label"));
        if let Some(entity_id) = &block.entity_id {
            self.add_entity_button(entity_id, "Otevřít entitu", current_entity_id);
        }
    }

    fn render_entity_reference(&self, block: &ContentBlockRecord, current_entity_id: &str) {
        let Some(entity_id) = &block.entity_id else {
            return;
        };
        let label = self
            .database
            .entity_detail(entity_id)
            .ok()
            .flatten()
            .map(|detail| detail.entity.label)
            .unwrap_or_else(|| block.title.clone().unwrap_or_else(|| entity_id.clone()));
        let button = gtk4::Button::with_label(&label);
        button.set_halign(gtk4::Align::Start);
        let renderer = self.clone();
        let current_id = current_entity_id.to_string();
        let target_id = entity_id.clone();
        button.connect_clicked(move |_| renderer.navigate(&current_id, &target_id));
        self.body.append(&button);
    }

    fn render_related_entities(&self, entity_id: &str) {
        match self.database.entity_detail(entity_id) {
            Ok(Some(detail)) => {
                for relation in detail.relations {
                    let button = gtk4::Button::with_label(&format!(
                        "{} → {}",
                        relation.predicate, relation.target_label
                    ));
                    button.set_halign(gtk4::Align::Fill);
                    let renderer = self.clone();
                    let current_id = entity_id.to_string();
                    let target_id = relation.target_id.clone();
                    button.connect_clicked(move |_| renderer.navigate(&current_id, &target_id));
                    self.body.append(&button);
                }
            }
            _ => {
                self.add_label("Související entity nejsou k dispozici.", Some("dim-label"));
            }
        }
    }

    fn add_entity_button(&self, entity_id: &str, label: &str, current_entity_id: &str) {
        let button = gtk4::Button::with_label(label);
        button.set_halign(gtk4::Align::Start);
        let renderer = self.clone();
        let current_id = current_entity_id.to_string();
        let target_id = entity_id.to_string();
        button.connect_clicked(move |_| renderer.navigate(&current_id, &target_id));
        self.body.append(&button);
    }

    fn render_image(&self, media: &MediaAssetRecord, current_entity_id: &str) {
        let Some(path) = media_path(media) else {
            self.add_label("Obrázek není dostupný offline.", Some("dim-label"));
            return;
        };
        let Ok(texture) = gtk4::gdk::Texture::from_filename(path) else {
            self.add_label("Obrázek se nepodařilo načíst.", Some("dim-label"));
            return;
        };
        let width = texture.width();
        let height = texture.height();
        let picture = gtk4::Picture::for_paintable(&texture);
        picture.set_size_request(width, height);
        let hotspots = self
            .database
            .entity_media(current_entity_id, &media.id)
            .unwrap_or_default();
        if hotspots.is_empty() {
            self.body.append(&picture);
            self.add_media_credit(media);
            return;
        }

        let overlay = gtk4::Overlay::new();
        overlay.set_size_request(width, height);
        overlay.set_child(Some(&picture));
        let fixed = gtk4::Fixed::new();
        fixed.set_size_request(width, height);
        overlay.add_overlay(&fixed);
        for hotspot in hotspots {
            let Some(json) = hotspot.hotspot_json.as_deref() else {
                continue;
            };
            let Some((x, y, target_id, label)) = parse_hotspot(json) else {
                continue;
            };
            let button = gtk4::Button::with_label(&label);
            button.add_css_class("map-label");
            let renderer = self.clone();
            let current_id = current_entity_id.to_string();
            button.connect_clicked(move |_| renderer.navigate(&current_id, &target_id));
            fixed.put(&button, x * width as f64, y * height as f64);
        }
        self.body.append(&overlay);
        self.add_media_credit(media);
    }

    fn render_embedded_video(&self, media: &MediaAssetRecord) {
        if media.uri.is_empty() {
            self.add_label(
                "Oficiální online video není k dispozici.",
                Some("dim-label"),
            );
            return;
        }
        let settings = webkit6::Settings::new();
        settings.set_enable_javascript(true);
        settings.set_enable_media(true);
        settings.set_media_playback_allows_inline(true);
        let video = webkit6::WebView::new();
        video.set_settings(&settings);
        video.set_size_request(-1, 360);
        self.body.append(&video);
        video.load_uri(&media.uri);
        self.add_label(
            "Oficiální online embed · přehrání vyžaduje internet, video se neukládá offline.",
            Some("dim-label"),
        );
        self.add_media_credit(media);
    }

    fn render_video(&self, media: &MediaAssetRecord) {
        let Some(path) = media_path(media) else {
            self.add_label("Video není dostupné offline.", Some("dim-label"));
            return;
        };
        let media_file = gtk4::MediaFile::for_filename(path);
        let video = gtk4::Video::for_media_stream(Some(&media_file));
        video.set_size_request(-1, 240);
        self.body.append(&video);
        let controls = gtk4::MediaControls::new(Some(&media_file));
        self.body.append(&controls);
        self.add_media_credit(media);
    }

    fn render_audio(&self, media: &MediaAssetRecord) {
        let Some(path) = media_path(media) else {
            self.add_label("Audio není dostupné offline.", Some("dim-label"));
            return;
        };
        let media_file = gtk4::MediaFile::for_filename(path);
        let controls = gtk4::MediaControls::new(Some(&media_file));
        self.body.append(&controls);
        self.add_media_credit(media);
    }

    fn add_media_credit(&self, media: &MediaAssetRecord) {
        self.add_label(
            &format!("Médium: {} · licence: {}", media.title, media.license_id),
            Some("dim-label"),
        );
    }

    fn add_label(&self, text: &str, css_class: Option<&str>) {
        let label = gtk4::Label::new(Some(text));
        label.set_xalign(0.0);
        label.set_wrap(true);
        if let Some(css_class) = css_class {
            label.add_css_class(css_class);
        }
        self.body.append(&label);
    }

    fn navigate(&self, current_entity_id: &str, target_entity_id: &str) {
        self.history
            .borrow_mut()
            .push(current_entity_id.to_string());
        self.show_entity(target_entity_id);
    }

    fn back(&self) {
        let previous = self.history.borrow_mut().pop();
        if let Some(entity_id) = previous {
            self.show_entity(&entity_id);
        } else if let Some(on_exit) = &self.on_exit {
            on_exit();
        } else {
            self.root.set_visible(false);
        }
    }

    fn show_error(&self, message: &str) {
        self.title.set_text("Chyba obsahu");
        clear_box(&self.body);
        self.add_label(message, Some("dim-label"));
    }
}

fn parse_hotspot(json: &str) -> Option<(f64, f64, String, String)> {
    let value: serde_json::Value = serde_json::from_str(json).ok()?;
    Some((
        value.get("x")?.as_f64()?,
        value.get("y")?.as_f64()?,
        value.get("target_entity_id")?.as_str()?.to_string(),
        value.get("label")?.as_str()?.to_string(),
    ))
}

fn media_path(media: &MediaAssetRecord) -> Option<PathBuf> {
    let path = PathBuf::from(media.local_path.as_ref()?);
    if path.is_absolute() {
        Some(path)
    } else {
        Some(Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join(path))
    }
}

fn clear_box(box_: &gtk4::Box) {
    while let Some(child) = box_.first_child() {
        box_.remove(&child);
    }
}
