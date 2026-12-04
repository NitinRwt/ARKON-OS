use gtk4::prelude::*;
use gtk4::glib;
use std::cell::RefCell;
use std::rc::Rc;

const NUM_WORKSPACES: usize = 10;

pub struct WorkspaceWidget {
    pub container: gtk4::Box,
    buttons: Vec<gtk4::Button>,
}

impl WorkspaceWidget {
    pub fn new() -> Self {
        let container = gtk4::Box::new(gtk4::Orientation::Horizontal, 0);
        let mut buttons = Vec::with_capacity(NUM_WORKSPACES);

        for i in 1..=NUM_WORKSPACES {
            let btn = gtk4::Button::with_label(&i.to_string());
            btn.add_css_class("workspace-btn");
            btn.connect_clicked(move |_| {
                switch_workspace(i);
            });
            container.append(&btn);
            buttons.push(btn);
        }

        let widget = Self { container, buttons };
        widget.start_ipc_listener();
        widget
    }

    fn start_ipc_listener(&self) {
        let (tx, rx) = glib::MainContext::channel::<WorkspaceState>(glib::Priority::DEFAULT);
        let buttons: Vec<gtk4::Button> = self.buttons.clone();

        std::thread::spawn(move || {
            crate::hyprland::listen_workspaces(tx);
        });

        let btns = Rc::new(RefCell::new(buttons));
        rx.attach(None, move |state| {
            let buttons = btns.borrow();
            for (i, btn) in buttons.iter().enumerate() {
                let ws = i + 1;
                btn.remove_css_class("active");
                btn.remove_css_class("occupied");
                if ws == state.active {
                    btn.add_css_class("active");
                } else if state.occupied.contains(&ws) {
                    btn.add_css_class("occupied");
                }
            }
            glib::ControlFlow::Continue
        });
    }
}

pub struct WorkspaceState {
    pub active: usize,
    pub occupied: Vec<usize>,
}

fn switch_workspace(id: usize) {
    std::thread::spawn(move || {
        crate::hyprland::dispatch(&format!("workspace {}", id));
    });
}
