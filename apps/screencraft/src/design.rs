//! The menu "Design": light or dark and the colours. A click shows and keeps them.
use crate::{icons::Icon, palette, theme, widgets};
use eframe::egui::{self, Ui};
use sc_core::config::Config;

/// What the user chose.
#[derive(Clone, Debug, PartialEq)]
pub struct Design {
    pub theme: String,
    pub dark: bool,
    pub follow_windows: bool,
}

impl Design {
    pub fn of(c: &Config) -> Self {
        Self {
            theme: c.theme.clone(),
            dark: c.dark_mode,
            follow_windows: c.follow_windows,
        }
    }

    pub fn put(&self, c: &mut Config) {
        c.theme.clone_from(&self.theme);
        (c.dark_mode, c.follow_windows) = (self.dark, self.follow_windows);
    }

    /// The same brightness with the next colours.
    pub fn next(&self) -> Self {
        let all = all();
        let now = all.iter().position(|d| d.0 == self.theme);
        Self {
            theme: all[now.map_or(0, |i| (i + 1) % all.len())].0.into(),
            ..self.clone()
        }
    }
}

/// Id and name of all colours; those of ScreenCraft itself are last.
pub fn all() -> Vec<(&'static str, &'static str)> {
    let own = (theme::OWN_ID, "ScreenCraft");
    palette::ALL
        .iter()
        .map(|p| (p.id, p.name))
        .chain([own])
        .collect()
}

/// Button with the menu, which stays open: the window behind it shows the choice.
pub fn button(ui: &mut Ui, now: &Design, compact: bool) -> Option<Design> {
    const TIP: &str = "Light or dark and the colours (F12: next design)";
    let button = if compact {
        widgets::icon_button(ui, Icon::Design, TIP, true, false)
    } else {
        widgets::button(
            ui,
            Some(Icon::Design),
            "Design",
            widgets::Kind::Ghost,
            true,
        )
        .on_hover_text(TIP)
    };
    let id = egui::Id::new("design-menu");
    if button.clicked() {
        ui.memory_mut(|m| m.toggle_popup(id));
    }
    let mut new = now.clone();
    egui::popup::popup_above_or_below_widget(
        ui,
        id,
        &button,
        egui::AboveOrBelow::Above,
        egui::popup::PopupCloseBehavior::CloseOnClickOutside,
        |ui| {
            ui.set_min_width(300.0);
            menu(ui, &mut new);
        },
    );
    (new != *now).then_some(new)
}

fn menu(ui: &mut Ui, d: &mut Design) {
    ui.horizontal(|ui| {
        for (name, dark, follow) in [
            ("Light", false, false),
            ("Dark", true, false),
            ("Like Windows", d.dark, true),
        ] {
            let on = follow == d.follow_windows && (follow || dark == d.dark);
            if theme::design_mark(ui, on, name).clicked() {
                (d.dark, d.follow_windows) = (dark, follow);
            }
        }
    });
    ui.separator();
    // two columns: one would be higher than a small window
    let all = all();
    let half = all.len().div_ceil(2);
    egui::Grid::new("designs")
        .num_columns(2)
        .spacing([18.0, 4.0])
        .show(ui, |ui| {
            for i in 0..half {
                for (id, name) in [i, i + half].into_iter().filter_map(|k| all.get(k)) {
                    if theme::design_mark(ui, d.theme == *id, name).clicked() {
                        d.theme = (*id).into();
                    }
                }
                ui.end_row();
            }
        });
    ui.separator();
    if theme::design_next(ui, "Next design").clicked() {
        *d = d.next();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn next_goes_through_all_and_comes_back() {
        let start = Design::of(&Config::default());
        let mut d = start.clone();
        for _ in 0..all().len() {
            let n = d.next();
            assert_ne!(n.theme, d.theme);
            assert_eq!(n.dark, start.dark);
            d = n;
        }
        assert_eq!(d, start);
    }
}
