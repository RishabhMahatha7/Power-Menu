
#![windows_subsystem = "windows"]

use eframe::egui;
use std::process::Command;

#[link(name = "PowrProf")]
unsafe extern "system" {
    fn SetSuspendState(
        hibernate: u8,
        force_critical: u8,
        disable_wake_event: u8,
    ) -> u8;
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([720.0, 340.0])
            .with_resizable(false)
            .with_decorations(false)
            .with_transparent(true),
        ..Default::default()
    };

    eframe::run_native(
        "PowerMenuV2",
        options,
        Box::new(|cc| Ok(Box::new(PowerMenuApp::new(cc)))),
    )
}

struct PowerMenuApp {
    icons: Vec<(egui::TextureHandle, &'static str)>,
    confirmation: Option<&'static str>,
    error: Option<String>,
}

impl PowerMenuApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let icon_data: [(&str, &[u8]); 6] = [
            ("Sleep", include_bytes!("../assets/icons/sleep.png")),
            ("Restart", include_bytes!("../assets/icons/restart.png")),
            ("Shutdown", include_bytes!("../assets/icons/shutdown.png")),
            ("Hibernate", include_bytes!("../assets/icons/hibernate.png")),
            ("Lock", include_bytes!("../assets/icons/lock.png")),
            ("Sign out", include_bytes!("../assets/icons/logout.png")),
        ];

        let icons = icon_data
            .iter()
            .map(|(name, bytes)| {
                let image = image::load_from_memory(bytes)
                    .expect("Failed to load PNG")
                    .to_rgba8();

                let size = [
                    image.width() as usize,
                    image.height() as usize,
                ];

                let color_image = egui::ColorImage::from_rgba_unmultiplied(
                    size,
                    image.as_raw(),
                );

                let texture = cc.egui_ctx.load_texture(
                    *name,
                    color_image,
                    egui::TextureOptions::LINEAR,
                );

                (texture, *name)
            })
            .collect();

        Self {
            icons,
            confirmation: None,
            error: None,
        }
    }

    fn execute_action(&mut self, action: &'static str) {
        let result = match action {
            "Sleep" => {
                let success = unsafe {
                    SetSuspendState(0, 0, 0)
                };

                if success == 0 {
                    Err(std::io::Error::last_os_error())
                } else {
                    Ok(())
                }
            }

            "Hibernate" => {
                Self::run_command("shutdown", &["/h"])
            }

            "Restart" => {
                Self::run_command("shutdown", &["/r", "/t", "0"])
            }

            "Shutdown" => {
                Self::run_command("shutdown", &["/s", "/t", "0"])
            }

            "Lock" => {
                Self::run_command(
                    "rundll32.exe",
                    &["user32.dll,LockWorkStation"],
                )
            }

            "Sign out" => {
                Self::run_command("shutdown", &["/l"])
            }

            _ => Ok(()),
        };

        if let Err(error) = result {
            self.error = Some(format!(
                "Could not execute {}:\n{}",
                action, error
            ));
        }
    }

    fn run_command(
        program: &str,
        args: &[&str],
    ) -> std::io::Result<()> {
        Command::new(program)
            .args(args)
            .spawn()
            .map(|_| ())
    }
}

impl eframe::App for PowerMenuApp {
    fn ui(
        &mut self,
        ui: &mut egui::Ui,
        _frame: &mut eframe::Frame,
    ) {
        ui.spacing_mut().item_spacing = egui::vec2(0.0, 0.0);

        let mut clicked_action: Option<&'static str> = None;

        egui::Frame::new()
            .fill(egui::Color32::TRANSPARENT)
            .inner_margin(egui::Margin::ZERO)
            .corner_radius(egui::CornerRadius::same(24))
            .stroke(egui::Stroke::new(
                1.5,
                egui::Color32::from_rgb(139, 92, 246),
            ))
            .show(ui, |ui| {
                ui.set_min_size(egui::vec2(720.0, 340.0));

                let button_size = egui::vec2(240.0, 170.0);

                egui::Grid::new("power_menu_grid")
                    .num_columns(3)
                    .spacing(egui::vec2(0.0, 0.0))
                    .show(ui, |ui| {
                        for (index, (texture, name)) in
                            self.icons.iter().enumerate()
                        {
                            let response = ui.allocate_response(
                                button_size,
                                egui::Sense::click(),
                            );

                            let hover = ui.ctx().animate_bool_with_time(
                                response.id,
                                response.hovered(),
                                0.18,
                            );

                            let pressed = ui.ctx().animate_bool_with_time(
                                response.id.with("pressed"),
                                response.is_pointer_button_down_on(),
                                0.10,
                            );

                            let alpha = (102.0 * hover) as u8;
                            let border_alpha = (190.0 * hover) as u8;

                            if hover > 0.0 {
                                ui.painter().rect_filled(
                                    response.rect,
                                    egui::CornerRadius::same(18),
                                    egui::Color32::from_rgba_unmultiplied(
                                        27, 11, 43, alpha,
                                    ),
                                );

                                ui.painter().rect_stroke(
                                    response.rect.shrink(2.0),
                                    egui::CornerRadius::same(18),
                                    egui::Stroke::new(
                                        1.2,
                                        egui::Color32::from_rgba_unmultiplied(
                                            180, 140, 255, border_alpha,
                                        ),
                                    ),
                                    egui::StrokeKind::Inside,
                                );
                            }

                            let original_size = texture.resolution_vec2();

                            let scale = 76.0
                                / original_size.x.max(original_size.y);

                            let base_size = original_size * scale;
                            let press_scale = 1.0 - (0.10 * pressed);
                            let icon_size = base_size * press_scale;

                            let icon_rect = egui::Rect::from_center_size(
                                response.rect.center(),
                                icon_size,
                            );

                            ui.painter().image(
                                texture.id(),
                                icon_rect,
                                egui::Rect::from_min_max(
                                    egui::Pos2::ZERO,
                                    egui::pos2(1.0, 1.0),
                                ),
                                egui::Color32::WHITE,
                            );

                            if response.hovered() {
                                ui.ctx().set_cursor_icon(
                                    egui::CursorIcon::PointingHand,
                                );
                            }

                            response.clone().on_hover_text(*name);

                            if response.clicked() {
                                clicked_action = Some(*name);
                            }

                            if (index + 1) % 3 == 0 {
                                ui.end_row();
                            }
                        }
                    });
            });

        // HANDLE MENU CLICKS
        if let Some(action) = clicked_action {
            match action {
                "Hibernate" | "Sign out" => {
                    self.confirmation = Some(action);
                }

                _ => {
                    self.execute_action(action);
                }
            }
        }

        let ctx = ui.ctx().clone();

        // CONFIRMATION DIALOG ANIMATION
        let fade = ctx.animate_bool_with_time(
            egui::Id::new("confirmation_fade"),
            self.confirmation.is_some(),
            0.18,
        );

        if fade > 0.0 {
            let screen = ctx.content_rect();

            ctx.layer_painter(egui::LayerId::new(
                egui::Order::Foreground,
                egui::Id::new("confirmation_backdrop"),
            ))
            .rect_filled(
                screen,
                egui::CornerRadius::ZERO,
                egui::Color32::from_black_alpha(
                    (100.0 * fade) as u8,
                ),
            );
        }

        // CONFIRMATION DIALOG
        if let Some(action) = self.confirmation {
            let mut confirm_clicked = false;
            let mut cancel_clicked = false;

            egui::Area::new(egui::Id::new("confirmation_dialog"))
                .order(egui::Order::Tooltip)
                .anchor(
                    egui::Align2::CENTER_CENTER,
                    egui::Vec2::ZERO,
                )
                .interactable(true)
                .show(&ctx, |ui| {
                    let alpha = (255.0 * fade) as u8;

                    egui::Frame::new()
                        .fill(egui::Color32::from_rgba_unmultiplied(
                            20, 12, 32, alpha,
                        ))
                        .stroke(egui::Stroke::new(
                            1.5,
                            egui::Color32::from_rgba_unmultiplied(
                                139, 92, 246, alpha,
                            ),
                        ))
                        .corner_radius(egui::CornerRadius::same(20))
                        .inner_margin(egui::Margin::same(24))
                        .show(ui, |ui| {
                            ui.set_min_width(290.0);

                            ui.vertical_centered(|ui| {
                                ui.label(
                                    egui::RichText::new(
                                        format!("Confirm {}", action),
                                    )
                                    .size(21.0)
                                    .strong()
                                    .color(
                                        egui::Color32::from_rgba_unmultiplied(
                                            220, 200, 255, alpha,
                                        ),
                                    ),
                                );

                                ui.add_space(12.0);

                                ui.label(
                                    egui::RichText::new(format!(
                                        "Are you sure you want to {}?",
                                        action.to_lowercase()
                                    ))
                                    .size(14.0)
                                    .color(
                                        egui::Color32::from_rgba_unmultiplied(
                                            210, 205, 220, alpha,
                                        ),
                                    ),
                                );

                                ui.add_space(24.0);

                                ui.horizontal(|ui| {
                                    let confirm = ui.add_sized(
                                        [125.0, 38.0],
                                        egui::Button::new(
                                            egui::RichText::new("Confirm")
                                                .color(egui::Color32::WHITE)
                                                .strong(),
                                        )
                                        .fill(
                                            egui::Color32::from_rgba_unmultiplied(
                                                139, 92, 246, alpha,
                                            ),
                                        ),
                                    );

                                    let cancel = ui.add_sized(
                                        [125.0, 38.0],
                                        egui::Button::new(
                                            egui::RichText::new("Cancel")
                                                .color(
                                                    egui::Color32::from_rgba_unmultiplied(
                                                        220, 205, 245, alpha,
                                                    ),
                                                ),
                                        )
                                        .fill(
                                            egui::Color32::from_rgba_unmultiplied(
                                                45, 30, 62, alpha,
                                            ),
                                        )
                                        .stroke(egui::Stroke::new(
                                            1.0,
                                            egui::Color32::from_rgba_unmultiplied(
                                                110, 75, 160, alpha,
                                            ),
                                        )),
                                    );

                                    confirm_clicked = confirm.clicked();
                                    cancel_clicked = cancel.clicked();
                                });
                            });
                        });
                });

            if confirm_clicked {
                self.confirmation = None;
                self.execute_action(action);
            }

            if cancel_clicked {
                self.confirmation = None;
            }
        }

        // ERROR DIALOG
        if let Some(message) = self.error.clone() {
            let mut close_error = false;

            egui::Window::new("PowerMenuV2 - Error")
                .collapsible(false)
                .resizable(false)
                .anchor(
                    egui::Align2::CENTER_CENTER,
                    egui::Vec2::ZERO,
                )
                .show(&ctx, |ui| {
                    ui.label(&message);
                    ui.add_space(12.0);

                    if ui.button("Close").clicked() {
                        close_error = true;
                    }
                });

            if close_error {
                self.error = None;
            }
        }
    }
}
