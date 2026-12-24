use eframe::egui::{self, Align, Color32, FontId, Layout, RichText, Stroke, Vec2};

const BG: Color32 = Color32::from_rgb(12, 15, 25);
const RAIL: Color32 = Color32::from_rgb(14, 18, 30);
const PANEL: Color32 = Color32::from_rgb(20, 25, 40);
const PANEL_RAISED: Color32 = Color32::from_rgb(29, 36, 55);
const TEXT: Color32 = Color32::from_rgb(235, 239, 249);
const MUTED: Color32 = Color32::from_rgb(143, 154, 179);
const ACCENT: Color32 = Color32::from_rgb(117, 129, 255);
const GREEN: Color32 = Color32::from_rgb(85, 211, 157);

struct Message {
    author: String,
    initials: String,
    time: String,
    text: String,
    color: Color32,
    own: bool,
}

impl Message {
    fn new(author: &str, initials: &str, time: &str, text: &str, color: Color32) -> Self {
        Self {
            author: author.to_owned(),
            initials: initials.to_owned(),
            time: time.to_owned(),
            text: text.to_owned(),
            color,
            own: false,
        }
    }
}

struct NoxtarlApp {
    channels: Vec<&'static str>,
    active_channel: usize,
    channel_messages: Vec<Vec<Message>>,
    input: String,
    search: String,
    members_open: bool,
    show_timestamps: bool,
    compact_mode: bool,
    settings_open: bool,
}

impl Default for NoxtarlApp {
    fn default() -> Self {
        let channels = vec!["general", "design-lab", "rust-builders"];
        let channel_messages = vec![
            vec![
                Message::new(
                    "Mira Chen",
                    "MC",
                    "9:41 AM",
                    "Morning, everyone. I pushed the new onboarding flow to the preview.",
                    Color32::from_rgb(239, 151, 190),
                ),
                Message::new(
                    "Theo Park",
                    "TP",
                    "9:43 AM",
                    "The softer contrast feels great. We should carry that through the channel list too.",
                    Color32::from_rgb(110, 196, 226),
                ),
                Message::new(
                    "You",
                    "YO",
                    "9:46 AM",
                    "Agreed. I'll tune the spacing and share a build here shortly.",
                    ACCENT,
                ),
                Message::new(
                    "Amara Okafor",
                    "AO",
                    "9:49 AM",
                    "Love the direction. The details are starting to feel really cohesive.",
                    Color32::from_rgb(242, 187, 105),
                ),
            ],
            vec![Message::new(
                "Theo Park",
                "TP",
                "10:02 AM",
                "A little depth and restrained color can make the interface feel layered without getting in the way.",
                Color32::from_rgb(110, 196, 226),
            )],
            vec![Message::new(
                "Amara Okafor",
                "AO",
                "10:18 AM",
                "The Rust client is taking shape. Next up: connect it to a real message service.",
                Color32::from_rgb(242, 187, 105),
            )],
        ];

        Self {
            channels,
            active_channel: 0,
            channel_messages,
            input: String::new(),
            search: String::new(),
            members_open: true,
            show_timestamps: true,
            compact_mode: false,
            settings_open: false,
        }
    }
}

impl NoxtarlApp {
    fn send_message(&mut self) {
        let text = self.input.trim();
        if text.is_empty() {
            return;
        }

        self.channel_messages[self.active_channel].push(Message {
            author: "You".to_owned(),
            initials: "YO".to_owned(),
            time: "now".to_owned(),
            text: text.to_owned(),
            color: ACCENT,
            own: true,
        });
        self.input.clear();
    }

    fn server_rail(&self, ui: &mut egui::Ui) {
        ui.vertical_centered(|ui| {
            ui.add_space(16.0);
            ui.label(
                RichText::new("N")
                    .font(FontId::proportional(24.0))
                    .strong()
                    .color(Color32::WHITE),
            );
            ui.add_space(18.0);
            for (symbol, active) in [("N", true), ("✦", false), ("◈", false), ("+", false)] {
                let fill = if active { ACCENT } else { PANEL_RAISED };
                let button = egui::Button::new(
                    RichText::new(symbol)
                        .size(20.0)
                        .strong()
                        .color(Color32::WHITE),
                )
                .fill(fill)
                .corner_radius(16.0)
                .min_size(Vec2::splat(46.0));
                let response = ui.add(button);
                if active {
                    ui.painter().rect_filled(
                        egui::Rect::from_min_size(
                            response.rect.left_top() - Vec2::new(8.0, -13.0),
                            Vec2::new(3.0, 20.0),
                        ),
                        2.0,
                        Color32::WHITE,
                    );
                }
                ui.add_space(10.0);
            }
        });
    }

    fn channel_sidebar(&mut self, ui: &mut egui::Ui) {
        ui.add_space(20.0);
        ui.horizontal(|ui| {
            ui.label(RichText::new("NOXTARL").size(14.0).strong().color(TEXT));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(RichText::new("⌄").size(18.0).color(MUTED));
            });
        });
        ui.add_space(7.0);
        ui.label(RichText::new("YOUR SPACE").size(10.0).strong().color(MUTED));
        ui.add_space(18.0);

        for (label, glyph) in [("Overview", "◫"), ("Events", "◷"), ("Saved", "◇")] {
            ui.horizontal(|ui| {
                ui.label(RichText::new(glyph).size(16.0).color(MUTED));
                ui.label(RichText::new(label).size(13.0).color(MUTED));
            });
            ui.add_space(13.0);
        }

        ui.add_space(13.0);
        ui.horizontal(|ui| {
            ui.label(RichText::new("CHANNELS").size(10.0).strong().color(MUTED));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(RichText::new("+").size(18.0).color(MUTED));
            });
        });
        ui.add_space(7.0);

        for (index, channel) in self.channels.iter().enumerate() {
            let selected = self.active_channel == index;
            let color = if selected { TEXT } else { MUTED };
            let fill = if selected {
                PANEL_RAISED
            } else {
                Color32::TRANSPARENT
            };
            if ui
                .add(
                    egui::Button::new(
                        RichText::new(format!("#  {channel}"))
                            .size(13.0)
                            .color(color),
                    )
                    .fill(fill)
                    .corner_radius(8.0)
                    .min_size(Vec2::new(ui.available_width(), 34.0)),
                )
                .clicked()
            {
                self.active_channel = index;
            }
        }

        ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
            egui::Frame::new()
                .fill(PANEL_RAISED)
                .corner_radius(12.0)
                .inner_margin(10.0)
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        avatar(ui, "YO", ACCENT, 34.0);
                        ui.vertical(|ui| {
                            ui.label(RichText::new("You").size(12.0).strong().color(TEXT));
                            ui.label(RichText::new("Online").size(10.0).color(GREEN));
                        });
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if ui.small_button(RichText::new("⚙").color(MUTED)).clicked() {
                                self.settings_open = !self.settings_open;
                            }
                        });
                    });
                });
            ui.add_space(12.0);
        });
    }

    fn chat_header(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.label(RichText::new("#").size(23.0).strong().color(MUTED));
            ui.vertical(|ui| {
                ui.label(
                    RichText::new(self.channels[self.active_channel])
                        .size(15.0)
                        .strong()
                        .color(TEXT),
                );
                ui.label(
                    RichText::new("A calm corner of the internet.")
                        .size(11.0)
                        .color(MUTED),
                );
            });
            ui.add_space(12.0);
            ui.separator();
            ui.add_space(4.0);

            let search = egui::TextEdit::singleline(&mut self.search)
                .hint_text("Search messages")
                .desired_width(170.0);
            ui.add(search);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let members_label = if self.members_open {
                    "Hide members"
                } else {
                    "Members"
                };
                if ui
                    .button(RichText::new(members_label).size(12.0).color(MUTED))
                    .clicked()
                {
                    self.members_open = !self.members_open;
                }
                ui.label(RichText::new("4 online").size(11.0).color(GREEN));
            });
        });
    }

    fn message_list(&self, ui: &mut egui::Ui) {
        let query = self.search.trim().to_lowercase();
        let messages = &self.channel_messages[self.active_channel];
        egui::ScrollArea::vertical()
            .stick_to_bottom(true)
            .auto_shrink([false, false])
            .show(ui, |ui| {
                ui.add_space(14.0);
                ui.label(RichText::new("TODAY").size(10.0).strong().color(MUTED));
                ui.add_space(14.0);
                for message in messages {
                    if !query.is_empty() && !message.text.to_lowercase().contains(&query) {
                        continue;
                    }
                    message_row(ui, message, self.show_timestamps, self.compact_mode);
                }
                if !query.is_empty()
                    && !messages
                        .iter()
                        .any(|message| message.text.to_lowercase().contains(&query))
                {
                    ui.label(RichText::new("No matching messages.").color(MUTED));
                }
                ui.add_space(12.0);
            });
    }

    fn composer(&mut self, ui: &mut egui::Ui) {
        egui::Frame::new()
            .fill(PANEL)
            .stroke(Stroke::new(1.0_f32, Color32::from_rgb(47, 56, 78)))
            .corner_radius(14.0)
            .inner_margin(egui::Margin::symmetric(12, 7))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("+").size(22.0).color(MUTED));
                    let response = ui.add(
                        egui::TextEdit::singleline(&mut self.input)
                            .hint_text(format!("Message #{}", self.channels[self.active_channel]))
                            .desired_width(ui.available_width() - 70.0)
                            .frame(false),
                    );
                    let enter = response.has_focus()
                        && ui.input(|input| input.key_pressed(egui::Key::Enter));
                    if ui
                        .add(
                            egui::Button::new(
                                RichText::new("Send")
                                    .size(12.0)
                                    .strong()
                                    .color(Color32::WHITE),
                            )
                            .fill(ACCENT)
                            .corner_radius(9.0),
                        )
                        .clicked()
                        || enter
                    {
                        self.send_message();
                    }
                });
            });
    }

    fn member_sidebar(&self, ui: &mut egui::Ui) {
        ui.add_space(23.0);
        ui.label(
            RichText::new("MEMBERS — 4")
                .size(10.0)
                .strong()
                .color(MUTED),
        );
        ui.add_space(14.0);
        for (name, status, initials, color) in [
            (
                "Mira Chen",
                "Designing",
                "MC",
                Color32::from_rgb(239, 151, 190),
            ),
            (
                "Theo Park",
                "In a meeting",
                "TP",
                Color32::from_rgb(110, 196, 226),
            ),
            (
                "Amara Okafor",
                "Around",
                "AO",
                Color32::from_rgb(242, 187, 105),
            ),
            ("You", "Online", "YO", ACCENT),
        ] {
            ui.horizontal(|ui| {
                avatar(ui, initials, color, 30.0);
                ui.vertical(|ui| {
                    ui.label(RichText::new(name).size(11.0).strong().color(TEXT));
                    ui.label(RichText::new(status).size(10.0).color(MUTED));
                });
            });
            ui.add_space(12.0);
        }
    }

    fn settings_window(&mut self, ctx: &egui::Context) {
        if self.settings_open {
            egui::Window::new("Quick settings")
                .collapsible(false)
                .resizable(false)
                .default_width(260.0)
                .show(ctx, |ui| {
                    ui.checkbox(&mut self.show_timestamps, "Show message timestamps");
                    ui.checkbox(&mut self.compact_mode, "Compact message spacing");
                    ui.add_space(8.0);
                    ui.label(
                        RichText::new("Preferences are currently stored for this session only.")
                            .size(10.0)
                            .color(MUTED),
                    );
                    if ui.button("Done").clicked() {
                        self.settings_open = false;
                    }
                });
        }
    }
}

impl eframe::App for NoxtarlApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let mut visuals = egui::Visuals::dark();
        visuals.panel_fill = BG;
        visuals.window_fill = PANEL;
        visuals.extreme_bg_color = RAIL;
        visuals.faint_bg_color = PANEL_RAISED;
        visuals.override_text_color = Some(TEXT);
        visuals.selection.bg_fill = ACCENT;
        visuals.widgets.noninteractive.bg_fill = PANEL;
        visuals.widgets.inactive.bg_fill = PANEL_RAISED;
        visuals.widgets.hovered.bg_fill = Color32::from_rgb(42, 51, 76);
        visuals.widgets.active.bg_fill = ACCENT;
        ctx.set_visuals(visuals);

        egui::SidePanel::left("server_rail")
            .exact_width(66.0)
            .resizable(false)
            .frame(egui::Frame::new().fill(RAIL))
            .show(ctx, |ui| self.server_rail(ui));
        egui::SidePanel::left("channel_sidebar")
            .exact_width(218.0)
            .resizable(false)
            .frame(egui::Frame::new().fill(PANEL))
            .show(ctx, |ui| self.channel_sidebar(ui));
        if self.members_open {
            egui::SidePanel::right("member_sidebar")
                .exact_width(196.0)
                .resizable(false)
                .frame(egui::Frame::new().fill(BG))
                .show(ctx, |ui| self.member_sidebar(ui));
        }

        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(BG))
            .show(ctx, |ui| {
                ui.add_space(11.0);
                self.chat_header(ui);
                ui.add_space(8.0);
                ui.separator();
                ui.add_space(3.0);

                let composer_height = 54.0;
                let available = ui.available_height();
                ui.allocate_ui_with_layout(
                    Vec2::new(ui.available_width(), available - composer_height),
                    Layout::top_down(Align::Min),
                    |ui| self.message_list(ui),
                );
                self.composer(ui);
            });

        self.settings_window(ctx);
    }
}

fn avatar(ui: &mut egui::Ui, initials: &str, color: Color32, size: f32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), egui::Sense::hover());
    ui.painter().circle_filled(rect.center(), size / 2.0, color);
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        initials,
        FontId::proportional(size * 0.34),
        Color32::WHITE,
    );
}

fn message_row(ui: &mut egui::Ui, message: &Message, show_timestamps: bool, compact: bool) {
    let gap = if compact { 6.0 } else { 14.0 };
    ui.add_space(gap);
    ui.horizontal_top(|ui| {
        avatar(ui, &message.initials, message.color, 38.0);
        ui.add_space(10.0);
        ui.vertical(|ui| {
            ui.horizontal(|ui| {
                let author_color = if message.own { ACCENT } else { TEXT };
                ui.label(
                    RichText::new(&message.author)
                        .size(13.0)
                        .strong()
                        .color(author_color),
                );
                if show_timestamps {
                    ui.label(RichText::new(&message.time).size(10.0).color(MUTED));
                }
            });
            ui.add_space(3.0);
            ui.label(
                RichText::new(&message.text)
                    .size(12.0)
                    .color(Color32::from_rgb(202, 210, 227)),
            );
        });
    });
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1440.0, 900.0])
            .with_min_inner_size([840.0, 560.0])
            .with_title("Noxtarl"),
        ..Default::default()
    };

    eframe::run_native(
        "Noxtarl",
        options,
        Box::new(|_creation_context| Ok(Box::<NoxtarlApp>::default())),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sending_message_adds_it_to_the_active_channel_and_clears_input() {
        let mut app = NoxtarlApp::default();
        let prior_count = app.channel_messages[0].len();
        app.input = "  Hello, Noxtarl!  ".to_owned();

        app.send_message();

        assert_eq!(app.channel_messages[0].len(), prior_count + 1);
        assert_eq!(
            app.channel_messages[0].last().unwrap().text,
            "Hello, Noxtarl!"
        );
        assert!(app.channel_messages[0].last().unwrap().own);
        assert!(app.input.is_empty());
    }

    #[test]
    fn blank_message_is_ignored() {
        let mut app = NoxtarlApp::default();
        let prior_count = app.channel_messages[0].len();
        app.input = "   ".to_owned();

        app.send_message();

        assert_eq!(app.channel_messages[0].len(), prior_count);
        assert_eq!(app.input, "   ");
    }
}
