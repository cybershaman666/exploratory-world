mod gl_renderer;
mod globe;

use std::cell::RefCell;
use std::rc::Rc;

use ew_core::{country_at, load_countries};
use gl_renderer::GlRenderer;
use globe::{GlobeModel, GlobeView, Projector};
use gtk4::glib;
use gtk4::prelude::*;
use gtk4::{GLArea, Orientation};
use libadwaita as adw;
use libadwaita::prelude::*;

struct UiState {
    view: GlobeView,
    selected: Option<usize>,
    press_position: Option<(f64, f64)>,
    drag_distance: f64,
}

impl Default for UiState {
    fn default() -> Self {
        Self {
            view: GlobeView::default(),
            selected: None,
            press_position: None,
            drag_distance: 0.0,
        }
    }
}

fn main() -> glib::ExitCode {
    let countries = load_countries().expect("bundled Natural Earth data should be valid");
    let app = adw::Application::new(Some("cz.exploratory_world.App"), Default::default());
    let model = Rc::new(GlobeModel::new(countries));

    app.connect_activate(move |app| {
        build_window(app, model.clone());
    });
    app.run()
}

fn build_window(app: &adw::Application, model: Rc<GlobeModel>) {
    let window = adw::ApplicationWindow::new(app);
    window.set_title(Some("Exploratory World"));
    window.set_default_size(1100, 760);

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
    content.append(&area);

    let panel = gtk4::Box::new(Orientation::Vertical, 12);
    panel.set_size_request(280, -1);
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

    let hint = gtk4::Label::new(Some(
        "Tažení otočí glóbus\nKolečko přiblíží či oddálí\nKliknutí vybere stát",
    ));
    hint.set_xalign(0.0);
    hint.set_wrap(true);
    hint.add_css_class("dim-label");
    panel.append(&hint);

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
    let renderer: Rc<RefCell<Option<GlRenderer>>> = Rc::new(RefCell::new(None));

    let render_model = model.clone();
    let render_state = state.clone();
    let render_renderer = renderer.clone();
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
        glib::Propagation::Proceed
    });

    let drag = gtk4::GestureDrag::new();
    drag.set_button(1);
    area.add_controller(drag.clone());

    let drag_state = state.clone();
    drag.connect_drag_begin(move |_, _, _| {
        let mut state = drag_state.borrow_mut();
        state.press_position = None;
        state.drag_distance = 0.0;
    });

    let drag_state = state.clone();
    let drag_area = area.clone();
    drag.connect_drag_update(move |_, dx, dy| {
        let mut state = drag_state.borrow_mut();
        state.view.yaw += dx as f32 * 0.008;
        state.view.pitch = (state.view.pitch + dy as f32 * 0.008).clamp(-1.35, 1.35);
        state.drag_distance += (dx * dx + dy * dy).sqrt();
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
    click.connect_released(move |_, _, x, y| {
        let selected = {
            let mut state = click_state.borrow_mut();
            let should_select = state.press_position.is_some() && state.drag_distance < 5.0;
            state.press_position = None;
            if should_select {
                let projector = Projector::new(
                    state.view,
                    click_area.width() as f32,
                    click_area.height() as f32,
                );
                state.selected = projector
                    .unproject(x as f32, y as f32)
                    .and_then(|(lon, lat)| country_at(&click_model.countries, lon, lat));
            }
            state.selected
        };
        update_context(
            &click_country_label,
            &click_detail_label,
            click_model.as_ref(),
            selected,
        );
        click_area.queue_render();
    });

    let scroll = gtk4::EventControllerScroll::new(gtk4::EventControllerScrollFlags::VERTICAL);
    area.add_controller(scroll.clone());
    let scroll_state = state.clone();
    let scroll_area = area.clone();
    scroll.connect_scroll(move |_, _, dy| {
        let mut state = scroll_state.borrow_mut();
        state.view.zoom = (state.view.zoom * (1.0 - dy as f32 * 0.001)).clamp(0.65, 4.0);
        scroll_area.queue_render();
        glib::Propagation::Proceed
    });

    let reset_state = state.clone();
    let reset_model = model.clone();
    let reset_area = area.clone();
    let reset_country_label = country_label.clone();
    let reset_detail_label = detail_label.clone();
    reset_button.connect_clicked(move |_| {
        {
            let mut state = reset_state.borrow_mut();
            state.view = GlobeView::default();
            state.selected = None;
        }
        update_context(
            &reset_country_label,
            &reset_detail_label,
            reset_model.as_ref(),
            None,
        );
        reset_area.queue_render();
    });

    window.present();
    area.queue_render();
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
