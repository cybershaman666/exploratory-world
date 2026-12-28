mod content;
mod gl_renderer;
mod globe;
mod inspector;

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

use content::ContentRenderer;
use ew_core::{country_at, load_countries};
use ew_storage::Database;
use gl_renderer::GlRenderer;
use globe::{lat_lon_to_vec3, view_for_location, GlobeMarker, GlobeModel, GlobeView, Projector};
use gtk4::glib;
use gtk4::prelude::*;
use gtk4::{GLArea, Orientation};
use inspector::KnowledgePanel;
use libadwaita as adw;
use libadwaita::prelude::*;

const ROTATION_SENSITIVITY: f32 = 0.0008;
const ZOOM_SENSITIVITY: f32 = 0.004;
const MIN_ZOOM: f32 = 0.75;
const MAX_ZOOM: f32 = 16.0;
const FOCUS_ZOOM: f32 = 3.2;
const LABEL_ZOOM_THRESHOLD: f32 = 1.25;
const CLICK_SLOP: f64 = 8.0;
const MARKER_CLICK_RADIUS: f32 = 18.0;

struct UiState {
    view: GlobeView,
    target_view: GlobeView,
    selected: Option<usize>,
    press_position: Option<(f64, f64)>,
    drag_distance: f64,
}

impl Default for UiState {
    fn default() -> Self {
        let view = GlobeView::default();
        Self {
            view,
            target_view: view,
            selected: None,
            press_position: None,
            drag_distance: 0.0,
        }
    }
}

fn main() -> glib::ExitCode {
    let countries = load_countries().expect("bundled Natural Earth data should be valid");
    let database = match Database::open_default() {
        Ok(database) => database,
        Err(error) => {
            eprintln!("Could not open persistent database: {error}; using in-memory seed");
            Database::open_in_memory().expect("in-memory seed should be valid")
        }
    };
    let markers = database.discovery_markers().unwrap_or_else(|error| {
        eprintln!("Could not load discovery markers: {error}");
        Vec::new()
    });
    let mut globe_model = GlobeModel::new(countries);
    globe_model.markers = markers
        .into_iter()
        .map(|marker| GlobeMarker {
            entity_id: marker.entity_id,
            title: marker.title,
            latitude: marker.latitude,
            longitude: marker.longitude,
        })
        .collect();
    let model = Rc::new(globe_model);
    let database = Rc::new(database);
    let app = adw::Application::new(Some("cz.exploratory_world.App"), Default::default());

    app.connect_activate(move |app| {
        build_window(app, model.clone(), database.clone());
    });
    app.run()
}

fn build_window(app: &adw::Application, model: Rc<GlobeModel>, database: Rc<Database>) {
    let window = adw::ApplicationWindow::new(app);
    window.set_title(Some("Exploratory World"));
    window.set_default_size(1100, 760);

    let css = gtk4::CssProvider::new();
    css.load_from_string(
        ".map-label { color: #f4f1e8; background-color: rgba(4, 14, 22, 0.78); padding: 4px 8px; border-radius: 6px; font-size: 12px; }",
    );
    gtk4::style_context_add_provider_for_display(
        &gtk4::prelude::RootExt::display(&window),
        &css,
        gtk4::STYLE_PROVIDER_PRIORITY_APPLICATION,
    );

    let header = adw::HeaderBar::new();
    let title = gtk4::Label::new(Some("Exploratory World"));
    header.set_title_widget(Some(&title));

    let content = gtk4::Box::new(Orientation::Horizontal, 0);
    content.set_hexpand(true);
    content.set_vexpand(true);

    let area = GLArea::new();
    <gtk4::GLArea as gtk4::prelude::GLAreaExt>::set_allowed_apis(&area, gtk4::gdk::GLAPI::GL);
    area.set_required_version(3, 3);
    area.set_auto_render(true);
    area.set_has_depth_buffer(false);
    area.set_hexpand(true);
    area.set_vexpand(true);
    area.set_size_request(640, 480);

    let globe_overlay = gtk4::Overlay::new();
    globe_overlay.set_hexpand(true);
    globe_overlay.set_vexpand(true);
    globe_overlay.set_child(Some(&area));
    let map_labels = gtk4::Fixed::new();
    map_labels.set_hexpand(true);
    map_labels.set_vexpand(true);
    map_labels.set_size_request(640, 480);
    map_labels.set_can_target(false);
    globe_overlay.add_overlay(&map_labels);
    content.append(&globe_overlay);

    let map_label = gtk4::Label::new(None);
    map_label.add_css_class("map-label");
    map_label.set_can_target(false);
    map_label.set_visible(false);
    map_labels.put(&map_label, 0.0, 0.0);

    let panel = gtk4::Box::new(Orientation::Vertical, 12);
    panel.set_size_request(300, -1);
    panel.set_margin_top(24);
    panel.set_margin_bottom(24);
    panel.set_margin_start(20);
    panel.set_margin_end(20);
    panel.set_valign(gtk4::Align::Start);

    let eyebrow = gtk4::Label::new(Some("PRŮZKUM SVĚTA"));
    eyebrow.set_xalign(0.0);
    eyebrow.add_css_class("heading");
    panel.append(&eyebrow);

    let country_label = gtk4::Label::new(Some("Klikněte na stát"));
    country_label.set_xalign(0.0);
    country_label.set_wrap(true);
    country_label.add_css_class("title-2");
    panel.append(&country_label);

    let detail_label = gtk4::Label::new(Some("Natural Earth 110m\nLokální data · offline"));
    detail_label.set_xalign(0.0);
    detail_label.set_wrap(true);
    detail_label.add_css_class("dim-label");
    panel.append(&detail_label);

    panel.append(&gtk4::Separator::new(Orientation::Horizontal));

    let mut knowledge_panel = KnowledgePanel::new(database.clone());
    panel.append(knowledge_panel.widget());

    let mut content_renderer = ContentRenderer::new(database.clone());
    let knowledge_root = knowledge_panel.widget().clone();
    let content_root = content_renderer.widget().clone();
    content_renderer.set_on_exit(Rc::new(move || {
        content_root.set_visible(false);
        knowledge_root.set_visible(true);
    }));
    panel.append(content_renderer.widget());

    let content_for_handler = content_renderer.clone();
    let knowledge_root_for_handler = knowledge_panel.widget().clone();
    let content_root_for_handler = content_renderer.widget().clone();
    knowledge_panel.set_open_handler(Rc::new(move |entity_id| {
        knowledge_root_for_handler.set_visible(false);
        content_for_handler.open_root(entity_id);
        content_root_for_handler.set_visible(true);
    }));

    let hint = gtk4::Label::new(Some(
        "Tažení otočí glóbus\nKolečko nebo +/− mění zoom\nObjev v panelu zaostří mapu",
    ));
    hint.set_xalign(0.0);
    hint.set_wrap(true);
    hint.add_css_class("dim-label");
    panel.append(&hint);

    let zoom_row = gtk4::Box::new(Orientation::Horizontal, 6);
    let zoom_out_button = gtk4::Button::with_label("−");
    let zoom_in_button = gtk4::Button::with_label("+");
    zoom_row.append(&zoom_out_button);
    zoom_row.append(&zoom_in_button);
    panel.append(&zoom_row);

    let focus_button = gtk4::Button::with_label("Přiblížit výběr");
    focus_button.set_sensitive(false);
    panel.append(&focus_button);

    let reset_button = gtk4::Button::with_label("Resetovat pohled");
    reset_button.set_halign(gtk4::Align::Start);
    panel.append(&reset_button);
    content.append(&panel);

    let root = gtk4::Box::new(Orientation::Vertical, 0);
    root.set_hexpand(true);
    root.set_vexpand(true);
    root.append(&header);
    root.append(&content);
    window.set_content(Some(&root));

    let state = Rc::new(RefCell::new(UiState::default()));
    let animation_running = Rc::new(Cell::new(false));
    let renderer: Rc<RefCell<Option<GlRenderer>>> = Rc::new(RefCell::new(None));

    let entity_focus_database = database.clone();
    let entity_focus_model = model.clone();
    let entity_focus_state = state.clone();
    let entity_focus_area = area.clone();
    let entity_focus_running = animation_running.clone();
    knowledge_panel.set_focus_handler(Rc::new(move |entity_id| {
        focus_entity(
            &entity_focus_database,
            &entity_focus_model,
            &entity_focus_state,
            entity_id,
        );
        ensure_animation(
            &entity_focus_state,
            &entity_focus_area,
            &entity_focus_running,
        );
        entity_focus_area.queue_render();
    }));

    let render_model = model.clone();
    let render_state = state.clone();
    let render_renderer = renderer.clone();
    let render_map_labels = map_labels.clone();
    let render_map_label = map_label.clone();
    area.connect_render(move |area, _context| {
        area.make_current();
        if render_renderer.borrow().is_none() {
            match GlRenderer::new() {
                Ok(created) => *render_renderer.borrow_mut() = Some(created),
                Err(error) => {
                    eprintln!("OpenGL initialization failed: {error}");
                    return glib::Propagation::Stop;
                }
            }
        }

        let state = render_state.borrow();
        let mut renderer = render_renderer.borrow_mut();
        if let Some(renderer) = renderer.as_mut() {
            renderer.render(
                render_model.as_ref(),
                state.view,
                area.width() as f32,
                area.height() as f32,
                state.selected,
            );
        }
        update_map_label(
            &render_map_labels,
            &render_map_label,
            render_model.as_ref(),
            &state,
            area.width() as f32,
            area.height() as f32,
        );
        glib::Propagation::Proceed
    });

    let drag = gtk4::GestureDrag::new();
    drag.set_button(1);
    area.add_controller(drag.clone());

    let drag_state = state.clone();
    drag.connect_drag_begin(move |_, _, _| {
        drag_state.borrow_mut().drag_distance = 0.0;
    });

    let drag_state = state.clone();
    let drag_area = area.clone();
    let drag_running = animation_running.clone();
    drag.connect_drag_update(move |_, dx, dy| {
        {
            let mut state = drag_state.borrow_mut();
            state.target_view.yaw += dx as f32 * ROTATION_SENSITIVITY;
            state.target_view.pitch =
                (state.target_view.pitch + dy as f32 * ROTATION_SENSITIVITY).clamp(-1.35, 1.35);
            state.drag_distance += (dx * dx + dy * dy).sqrt();
        }
        ensure_animation(&drag_state, &drag_area, &drag_running);
        drag_area.queue_render();
    });

    let click = gtk4::GestureClick::new();
    click.set_button(1);
    area.add_controller(click.clone());

    let click_state = state.clone();
    click.connect_pressed(move |_, _, x, y| {
        let mut state = click_state.borrow_mut();
        state.press_position = Some((x, y));
        state.drag_distance = 0.0;
    });

    let click_state = state.clone();
    let click_model = model.clone();
    let click_area = area.clone();
    let click_country_label = country_label.clone();
    let click_detail_label = detail_label.clone();
    let click_focus_button = focus_button.clone();
    let click_knowledge_panel = knowledge_panel.clone();
    let click_content_renderer = content_renderer.clone();
    let click_content_root = content_renderer.widget().clone();
    let click_knowledge_root = knowledge_panel.widget().clone();
    click.connect_released(move |_, _, x, y| {
        let mut opened_marker = None;
        let selected = {
            let mut state = click_state.borrow_mut();
            let should_select = state.press_position.is_some() && state.drag_distance < CLICK_SLOP;
            state.press_position = None;
            if should_select {
                opened_marker = marker_at(
                    &click_model,
                    state.view,
                    click_area.width() as f32,
                    click_area.height() as f32,
                    x as f32,
                    y as f32,
                );
                if opened_marker.is_none() {
                    let projector = Projector::new(
                        state.view,
                        click_area.width() as f32,
                        click_area.height() as f32,
                    );
                    state.selected = projector
                        .unproject(x as f32, y as f32)
                        .and_then(|(lon, lat)| country_at(&click_model.countries, lon, lat));
                } else {
                    state.selected = None;
                }
            }
            state.selected
        };
        if let Some(entity_id) = opened_marker {
            click_content_renderer.open_root(&entity_id);
            click_content_root.set_visible(true);
            click_knowledge_root.set_visible(false);
        } else {
            click_content_root.set_visible(false);
            click_knowledge_root.set_visible(true);
            update_context(
                &click_country_label,
                &click_detail_label,
                click_model.as_ref(),
                selected,
            );
            click_focus_button.set_sensitive(selected.is_some());
            let selected_place_id = selected.map(|index| click_model.countries[index].id.clone());
            click_knowledge_panel.show_place(selected_place_id.as_deref());
        }
        click_area.queue_render();
    });

    let scroll = gtk4::EventControllerScroll::new(gtk4::EventControllerScrollFlags::VERTICAL);
    area.add_controller(scroll.clone());
    let scroll_state = state.clone();
    let scroll_area = area.clone();
    let scroll_running = animation_running.clone();
    scroll.connect_scroll(move |_, _, dy| {
        {
            let mut state = scroll_state.borrow_mut();
            let factor = (-dy as f32 * ZOOM_SENSITIVITY).exp();
            state.target_view.zoom = (state.target_view.zoom * factor).clamp(MIN_ZOOM, MAX_ZOOM);
        }
        ensure_animation(&scroll_state, &scroll_area, &scroll_running);
        scroll_area.queue_render();
        glib::Propagation::Proceed
    });

    connect_zoom_button(&zoom_out_button, &state, &area, &animation_running, 0.65);
    connect_zoom_button(&zoom_in_button, &state, &area, &animation_running, 1.55);

    let focus_state = state.clone();
    let focus_model = model.clone();
    let focus_area = area.clone();
    let focus_running = animation_running.clone();
    focus_button.connect_clicked(move |_| {
        let target = {
            let state = focus_state.borrow();
            state.selected.and_then(|index| {
                let (lon, lat) = focus_model.country_center(index)?;
                Some(view_for_location(
                    lon,
                    lat,
                    state.target_view.zoom.max(FOCUS_ZOOM),
                ))
            })
        };
        if let Some(target) = target {
            focus_state.borrow_mut().target_view = target;
            ensure_animation(&focus_state, &focus_area, &focus_running);
            focus_area.queue_render();
        }
    });

    let reset_state = state.clone();
    let reset_model = model.clone();
    let reset_area = area.clone();
    let reset_running = animation_running.clone();
    let reset_country_label = country_label.clone();
    let reset_detail_label = detail_label.clone();
    let reset_focus_button = focus_button.clone();
    let reset_knowledge_panel = knowledge_panel.clone();
    let reset_content_root = content_renderer.widget().clone();
    let reset_knowledge_root = knowledge_panel.widget().clone();
    reset_button.connect_clicked(move |_| {
        {
            let mut state = reset_state.borrow_mut();
            state.target_view = GlobeView::default();
            state.selected = None;
        }
        update_context(
            &reset_country_label,
            &reset_detail_label,
            reset_model.as_ref(),
            None,
        );
        reset_focus_button.set_sensitive(false);
        reset_content_root.set_visible(false);
        reset_knowledge_root.set_visible(true);
        reset_knowledge_panel.show_place(None);
        ensure_animation(&reset_state, &reset_area, &reset_running);
        reset_area.queue_render();
    });

    knowledge_panel.show_place(None);
    window.present();
    area.queue_render();
}

fn focus_entity(
    database: &Database,
    model: &GlobeModel,
    state: &Rc<RefCell<UiState>>,
    entity_id: &str,
) {
    let zoom = state.borrow().target_view.zoom.max(FOCUS_ZOOM);
    let direct_location = database
        .entity_location(entity_id)
        .ok()
        .flatten()
        .map(|location| view_for_location(location.longitude, location.latitude, zoom));
    let mut selected_country = None;
    let target = direct_location.or_else(|| {
        let place_id = database
            .discovery_place_for_entity(entity_id)
            .ok()
            .flatten()?;
        let index = model
            .countries
            .iter()
            .position(|country| country.id == place_id)?;
        let (longitude, latitude) = model.country_center(index)?;
        selected_country = Some(index);
        Some(view_for_location(longitude, latitude, zoom))
    });
    if let Some(target) = target {
        let mut state = state.borrow_mut();
        state.target_view = target;
        state.selected = selected_country;
    }
}

fn marker_at(
    model: &GlobeModel,
    view: GlobeView,
    width: f32,
    height: f32,
    x: f32,
    y: f32,
) -> Option<String> {
    let projector = Projector::new(view, width, height);
    model.markers.iter().find_map(|marker| {
        let view_point = projector.view_point(lat_lon_to_vec3([marker.longitude, marker.latitude]));
        if view_point.z <= 0.05 {
            return None;
        }
        let screen = projector.project_view(view_point);
        let distance_squared = (screen[0] - x).powi(2) + (screen[1] - y).powi(2);
        (distance_squared <= MARKER_CLICK_RADIUS.powi(2)).then(|| marker.entity_id.clone())
    })
}

fn ensure_animation(state: &Rc<RefCell<UiState>>, area: &GLArea, running: &Rc<Cell<bool>>) {
    if running.replace(true) {
        return;
    }
    let state = Rc::clone(state);
    let area = area.clone();
    let running = Rc::clone(running);
    glib::timeout_add_local(Duration::from_millis(16), move || {
        let settled = {
            let mut state = state.borrow_mut();
            let next = state.view.interpolate(state.target_view, 0.24);
            let settled = next.is_close_to(state.target_view);
            state.view = if settled { state.target_view } else { next };
            settled
        };
        area.queue_render();
        if settled {
            running.set(false);
            glib::ControlFlow::Break
        } else {
            glib::ControlFlow::Continue
        }
    });
}

fn connect_zoom_button(
    button: &gtk4::Button,
    state: &Rc<RefCell<UiState>>,
    area: &GLArea,
    running: &Rc<Cell<bool>>,
    factor: f32,
) {
    let state = Rc::clone(state);
    let area = area.clone();
    let running = Rc::clone(running);
    button.connect_clicked(move |_| {
        {
            let mut state = state.borrow_mut();
            state.target_view.zoom = (state.target_view.zoom * factor).clamp(MIN_ZOOM, MAX_ZOOM);
        }
        ensure_animation(&state, &area, &running);
        area.queue_render();
    });
}

fn update_map_label(
    fixed: &gtk4::Fixed,
    label: &gtk4::Label,
    model: &GlobeModel,
    state: &UiState,
    width: f32,
    height: f32,
) {
    let Some(index) = state.selected else {
        label.set_visible(false);
        return;
    };
    if state.view.zoom < LABEL_ZOOM_THRESHOLD {
        label.set_visible(false);
        return;
    }
    let Some((lon, lat)) = model.country_center(index) else {
        label.set_visible(false);
        return;
    };
    let projector = Projector::new(state.view, width, height);
    let view_point = projector.view_point(lat_lon_to_vec3([lon, lat]));
    if view_point.z <= 0.05 {
        label.set_visible(false);
        return;
    }
    let screen = projector.project_view(view_point);
    label.set_text(&model.countries[index].name);
    fixed.move_(label, screen[0] as f64 + 8.0, screen[1] as f64 - 12.0);
    label.set_visible(true);
}

fn update_context(
    country_label: &gtk4::Label,
    detail_label: &gtk4::Label,
    model: &GlobeModel,
    selected: Option<usize>,
) {
    if let Some(index) = selected {
        let country = &model.countries[index];
        country_label.set_text(&country.name);
        let iso = if country.iso_a3.is_empty() || country.iso_a3 == "-99" {
            "ISO neuvedeno"
        } else {
            country.iso_a3.as_str()
        };
        detail_label.set_text(&format!("{iso}\nNatural Earth 110m · lokální data"));
    } else {
        country_label.set_text("Klikněte na stát");
        detail_label.set_text("Natural Earth 110m\nLokální data · offline");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn marker_hit_test_uses_the_visible_projection() {
        let mut model = GlobeModel::new(Vec::new());
        model.markers.push(GlobeMarker {
            entity_id: "vehicle-rv-investigator".to_string(),
            title: "RV Investigator".to_string(),
            latitude: -12.0,
            longitude: -145.0,
        });
        let view = view_for_location(-145.0, -12.0, 1.0);
        assert_eq!(
            marker_at(&model, view, 800.0, 600.0, 400.0, 300.0).as_deref(),
            Some("vehicle-rv-investigator")
        );
        assert_eq!(marker_at(&model, view, 800.0, 600.0, 0.0, 0.0), None);
    }

    #[test]
    fn focus_entity_uses_direct_coordinates() {
        let database = Database::open_in_memory().expect("in-memory database");
        let model = GlobeModel::new(Vec::new());
        let state = Rc::new(RefCell::new(UiState::default()));
        focus_entity(&database, &model, &state, "vehicle-rv-investigator");

        let target = state.borrow().target_view;
        let projector = Projector::new(target, 800.0, 600.0);
        let view_point = projector.view_point(lat_lon_to_vec3([-145.0, -12.0]));
        assert!(view_point.x.abs() < 0.001);
        assert!(view_point.y.abs() < 0.001);
        assert!(target.zoom >= FOCUS_ZOOM);
    }

    #[test]
    fn focus_entity_uses_the_discovery_country() {
        let database = Database::open_in_memory().expect("in-memory database");
        let model = GlobeModel::new(load_countries().expect("countries"));
        let state = Rc::new(RefCell::new(UiState::default()));
        focus_entity(&database, &model, &state, "building-eiffel");

        let state = state.borrow();
        let index = state.selected.expect("selected country");
        assert_eq!(model.countries[index].id, "FRA");
        let (longitude, latitude) = model.country_center(index).expect("country center");
        let expected = view_for_location(longitude, latitude, FOCUS_ZOOM);
        assert!((state.target_view.yaw - expected.yaw).abs() < 0.001);
        assert!((state.target_view.pitch - expected.pitch).abs() < 0.001);
        assert_eq!(state.target_view.zoom, FOCUS_ZOOM);
    }
}
