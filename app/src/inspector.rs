use std::cell::RefCell;
use std::rc::Rc;

use ew_storage::Database;
use gtk4::prelude::*;

type EntityOpenHandler = Rc<dyn Fn(&str)>;

#[derive(Clone)]
pub struct KnowledgePanel {
    root: gtk4::Box,
    discovery_root: gtk4::Box,
    discovery_list: gtk4::Box,
    inspector_root: gtk4::Box,
    inspector_title: gtk4::Label,
    inspector_details: gtk4::Label,
    inspector_source: gtk4::LinkButton,
    inspector_relations: gtk4::Box,
    database: Rc<Database>,
    history: Rc<RefCell<Vec<String>>>,
    open_handler: Option<EntityOpenHandler>,
    focus_handler: Option<EntityOpenHandler>,
}

impl KnowledgePanel {
    pub fn new(database: Rc<Database>) -> Self {
        let root = gtk4::Box::new(gtk4::Orientation::Vertical, 12);

        let discovery_root = gtk4::Box::new(gtk4::Orientation::Vertical, 8);
        let discovery_title = gtk4::Label::new(Some("CO JE TADY ZAJÍMAVÉHO?"));
        discovery_title.set_xalign(0.0);
        discovery_title.add_css_class("heading");
        discovery_root.append(&discovery_title);
        let discovery_list = gtk4::Box::new(gtk4::Orientation::Vertical, 6);
        discovery_root.append(&discovery_list);
        let random_button = gtk4::Button::with_label("Náhodný objev");
        random_button.set_halign(gtk4::Align::Start);
        discovery_root.append(&random_button);

        let inspector_root = gtk4::Box::new(gtk4::Orientation::Vertical, 8);
        inspector_root.set_visible(false);
        let back_button = gtk4::Button::with_label("← Zpět na objevy");
        back_button.set_halign(gtk4::Align::Start);
        inspector_root.append(&back_button);
        let inspector_title = gtk4::Label::new(None);
        inspector_title.set_xalign(0.0);
        inspector_title.set_wrap(true);
        inspector_title.add_css_class("title-2");
        inspector_root.append(&inspector_title);
        let inspector_details = gtk4::Label::new(None);
        inspector_details.set_xalign(0.0);
        inspector_details.set_wrap(true);
        inspector_details.add_css_class("dim-label");
        inspector_root.append(&inspector_details);
        let inspector_source = gtk4::LinkButton::with_label("", "Otevřít zdroj");
        inspector_source.set_halign(gtk4::Align::Start);
        inspector_root.append(&inspector_source);
        let relations_title = gtk4::Label::new(Some("SOUVISLOSTI"));
        relations_title.set_xalign(0.0);
        relations_title.add_css_class("heading");
        inspector_root.append(&relations_title);
        let inspector_relations = gtk4::Box::new(gtk4::Orientation::Vertical, 6);
        inspector_root.append(&inspector_relations);

        root.append(&discovery_root);
        root.append(&inspector_root);

        let panel = Self {
            root,
            discovery_root,
            discovery_list,
            inspector_root,
            inspector_title,
            inspector_details,
            inspector_source,
            inspector_relations,
            database,
            history: Rc::new(RefCell::new(Vec::new())),
            open_handler: None,
            focus_handler: None,
        };

        let random_panel = panel.clone();
        random_button.connect_clicked(move |_| random_panel.show_random());
        let back_panel = panel.clone();
        back_button.connect_clicked(move |_| back_panel.back());
        panel
    }

    pub fn widget(&self) -> &gtk4::Box {
        &self.root
    }

    pub fn set_open_handler(&mut self, handler: EntityOpenHandler) {
        self.open_handler = Some(handler);
    }

    pub fn set_focus_handler(&mut self, handler: EntityOpenHandler) {
        self.focus_handler = Some(handler);
    }

    fn focus(&self, entity_id: &str) {
        if let Some(handler) = &self.focus_handler {
            handler(entity_id);
        }
    }

    fn open_entity(&self, entity_id: &str) -> bool {
        let has_document = self
            .database
            .document_for_entity(entity_id)
            .ok()
            .flatten()
            .is_some();
        if has_document {
            self.focus(entity_id);
            if let Some(handler) = &self.open_handler {
                handler(entity_id);
                return true;
            }
        }
        false
    }

    pub fn show_place(&self, place_id: Option<&str>) {
        self.history.borrow_mut().clear();
        self.inspector_root.set_visible(false);
        self.discovery_root.set_visible(true);
        clear_box(&self.discovery_list);

        let discoveries = match self.database.discoveries_for_place(place_id) {
            Ok(discoveries) => discoveries,
            Err(error) => {
                self.show_message(&format!("Databázi se nepodařilo načíst: {error}"));
                return;
            }
        };
        if discoveries.is_empty() {
            self.show_message("Pro tuto oblast zatím nejsou kurátorované objevy.");
            return;
        }

        for discovery in discoveries {
            let button = gtk4::Button::with_label(&discovery.title);
            button.set_halign(gtk4::Align::Fill);
            button.set_tooltip_text(Some(&discovery.summary));
            let panel = self.clone();
            let entity_id = discovery.entity_id.clone();
            button.connect_clicked(move |_| {
                if !panel.open_entity(&entity_id) {
                    panel.open_root(&entity_id);
                }
            });
            self.discovery_list.append(&button);
        }
    }

    pub fn show_random(&self) {
        match self.database.random_discovery() {
            Ok(Some(discovery)) => self.open_root(&discovery.entity_id),
            Ok(None) => self.show_message("Zatím nejsou k dispozici žádné objevy."),
            Err(error) => self.show_message(&format!("Objev se nepodařilo načíst: {error}")),
        }
    }

    fn open_root(&self, entity_id: &str) {
        self.history.borrow_mut().clear();
        self.show_entity(entity_id);
    }

    fn show_entity(&self, entity_id: &str) {
        self.focus(entity_id);
        let detail = match self.database.entity_detail(entity_id) {
            Ok(Some(detail)) => detail,
            Ok(None) => {
                self.show_message("Entita nebyla nalezena.");
                return;
            }
            Err(error) => {
                self.show_message(&format!("Entitu se nepodařilo načíst: {error}"));
                return;
            }
        };

        self.discovery_root.set_visible(false);
        self.inspector_root.set_visible(true);
        self.inspector_title.set_text(&detail.entity.label);
        let mut details = format!(
            "{}\n{}",
            detail.entity.type_label, detail.entity.description
        );
        for attribute in &detail.attributes {
            let unit = attribute
                .unit
                .as_deref()
                .map(|unit| format!(" {unit}"))
                .unwrap_or_default();
            details.push_str(&format!(
                "\n{}: {}{} [{}]",
                attribute.key, attribute.value_text, unit, attribute.verification_status
            ));
        }
        self.inspector_details.set_text(&details);
        self.inspector_source
            .set_label(&format!("Zdroj: {}", detail.source.title));
        self.inspector_source.set_uri(&detail.source.url);
        self.inspector_source.set_visible(true);

        clear_box(&self.inspector_relations);
        for relation in detail.relations {
            let mut label = format!("{} → {}", relation.predicate, relation.target_label);
            if relation.valid_from.is_some() || relation.valid_to.is_some() {
                label.push_str(&format!(
                    " ({}–{})",
                    relation.valid_from.as_deref().unwrap_or("?"),
                    relation.valid_to.as_deref().unwrap_or("?")
                ));
            }
            let button = gtk4::Button::with_label(&label);
            button.set_halign(gtk4::Align::Fill);
            button.set_tooltip_text(Some(&format!(
                "{} · {}",
                relation.source_id, relation.verification_status
            )));
            let panel = self.clone();
            let current_id = entity_id.to_string();
            let target_id = relation.target_id.clone();
            button.connect_clicked(move |_| {
                if !panel.open_entity(&target_id) {
                    panel.history.borrow_mut().push(current_id.clone());
                    panel.show_entity(&target_id);
                }
            });
            self.inspector_relations.append(&button);
        }
    }

    fn back(&self) {
        let previous = self.history.borrow_mut().pop();
        if let Some(entity_id) = previous {
            self.show_entity(&entity_id);
        } else {
            self.inspector_root.set_visible(false);
            self.discovery_root.set_visible(true);
        }
    }

    fn show_message(&self, message: &str) {
        clear_box(&self.discovery_list);
        let label = gtk4::Label::new(Some(message));
        label.set_xalign(0.0);
        label.set_wrap(true);
        label.add_css_class("dim-label");
        self.discovery_list.append(&label);
        self.inspector_root.set_visible(false);
        self.discovery_root.set_visible(true);
    }
}

fn clear_box(box_: &gtk4::Box) {
    while let Some(child) = box_.first_child() {
        box_.remove(&child);
    }
}
