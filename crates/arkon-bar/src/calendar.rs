use gtk4::prelude::*;
use gtk4::glib;
use gtk4_layer_shell as layer_shell;
use chrono::{Datelike, Local, NaiveDate};

pub struct CalendarPopup {
    pub window: gtk4::Window,
}

impl CalendarPopup {
    pub fn new(app: &gtk4::Application) -> Self {
        let window = gtk4::Window::builder()
            .application(app)
            .default_width(300)
            .default_height(10)
            .build();

        layer_shell::init_for_window(&window);
        layer_shell::set_layer(&window, layer_shell::Layer::Overlay);
        layer_shell::set_anchor(&window, layer_shell::Edge::Top, true);
        layer_shell::set_anchor(&window, layer_shell::Edge::Right, true);
        layer_shell::set_margin(&window, layer_shell::Edge::Top, 42);
        layer_shell::set_margin(&window, layer_shell::Edge::Right, 60);
        layer_shell::set_namespace(&window, "arkon-calendar");
        layer_shell::set_keyboard_mode(&window, layer_shell::KeyboardMode::OnDemand);

        let provider = gtk4::CssProvider::new();
        provider.load_from_string(arkon_theme::quicksettings_css());
        gtk4::style_context_add_provider_for_display(
            &gtk4::gdk::Display::default().expect("no display"),
            &provider,
            gtk4::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );

        let cal_provider = gtk4::CssProvider::new();
        cal_provider.load_from_string(CAL_CSS);
        gtk4::style_context_add_provider_for_display(
            &gtk4::gdk::Display::default().expect("no display"),
            &cal_provider,
            gtk4::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );

        let main_box = gtk4::Box::new(gtk4::Orientation::Vertical, 8);
        main_box.add_css_class("qs-panel");

        let now = Local::now();

        // ── Date header ───────────────────────────────────────────────────
        let date_label = gtk4::Label::new(Some(
            &now.format("%A, %B %e").to_string(),
        ));
        date_label.add_css_class("cal-date");
        main_box.append(&date_label);

        let time_label = gtk4::Label::new(Some(
            &now.format("%I:%M %p").to_string(),
        ));
        time_label.add_css_class("cal-time");
        main_box.append(&time_label);

        {
            let time_label = time_label.clone();
            glib::timeout_add_seconds_local(1, move || {
                let now = Local::now();
                time_label.set_text(&now.format("%I:%M %p").to_string());
                glib::ControlFlow::Continue
            });
        }

        // ── Calendar grid ─────────────────────────────────────────────────
        let month_label = gtk4::Label::new(Some(
            &now.format("%B %Y").to_string(),
        ));
        month_label.add_css_class("cal-month");
        main_box.append(&month_label);

        let grid = build_month_grid(now.year(), now.month(), now.day());
        main_box.append(&grid);

        // Close on Escape
        let esc = gtk4::EventControllerKey::new();
        let win = window.clone();
        esc.connect_key_pressed(move |_, key, _, _| {
            if key == gtk4::gdk::Key::Escape {
                win.set_visible(false);
                glib::Propagation::Stop
            } else {
                glib::Propagation::Proceed
            }
        });
        window.add_controller(esc);

        window.set_child(Some(&main_box));

        Self { window }
    }

    pub fn toggle(&self) {
        self.window.set_visible(!self.window.is_visible());
    }
}

fn build_month_grid(year: i32, month: u32, today: u32) -> gtk4::Grid {
    let grid = gtk4::Grid::new();
    grid.add_css_class("cal-grid");
    grid.set_column_homogeneous(true);
    grid.set_row_spacing(2);
    grid.set_column_spacing(2);

    let days = ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"];
    for (i, day) in days.iter().enumerate() {
        let label = gtk4::Label::new(Some(day));
        label.add_css_class("cal-header");
        grid.attach(&label, i as i32, 0, 1, 1);
    }

    let first = match NaiveDate::from_ymd_opt(year, month, 1) {
        Some(d) => d,
        None => return grid,
    };

    // Monday = 0
    let start_weekday = first.weekday().num_days_from_monday() as i32;
    let days_in_month = days_in_month(year, month);

    let mut row = 1;
    let mut col = start_weekday;

    for day in 1..=days_in_month {
        let label = gtk4::Label::new(Some(&day.to_string()));
        label.add_css_class("cal-day");
        label.set_width_chars(3);

        if day == today {
            label.add_css_class("cal-today");
        }

        grid.attach(&label, col, row, 1, 1);

        col += 1;
        if col > 6 {
            col = 0;
            row += 1;
        }
    }

    grid
}

fn days_in_month(year: i32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if (year % 4 == 0 && year % 100 != 0) || year % 400 == 0 {
                29
            } else {
                28
            }
        }
        _ => 30,
    }
}

const CAL_CSS: &str = r#"
.cal-date {
    color: #dce6fa;
    font-size: 18px;
    font-weight: 600;
}

.cal-time {
    color: #306aff;
    font-size: 32px;
    font-weight: 700;
    margin-bottom: 8px;
}

.cal-month {
    color: #8ca0c8;
    font-size: 13px;
    font-weight: 600;
    margin-bottom: 4px;
}

.cal-grid {
    padding: 4px;
}

.cal-header {
    color: #647aaa;
    font-size: 11px;
    font-weight: 600;
    padding: 4px 2px;
}

.cal-day {
    color: #8ca0c8;
    font-size: 12px;
    padding: 6px 2px;
    border-radius: 6px;
    transition: all 150ms ease;
}

.cal-day:hover {
    background-color: rgba(48, 106, 255, 0.1);
}

.cal-today {
    background-color: rgba(48, 106, 255, 0.2);
    color: #306aff;
    font-weight: 700;
    border-radius: 50%;
}
"#;
