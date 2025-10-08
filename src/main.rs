use eframe::egui;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([600.0, 400.0]),
        ..Default::default()
    };

    eframe::run_native(
        "egui demo app",
        options,
        Box::new(|_cc| Ok(Box::<DemoApp>::default())),
    )
}

#[derive(Default)]
struct DemoApp {
    clicks: usize,
    checkbox: bool,
    radio: u32,
    slider_value: f32,
    text_input: String,
    combo_choice: String,
}

impl eframe::App for DemoApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("Демо основных элементов egui");

            ui.separator();
            ui.label("1. Кнопка:");
            if ui.button("Нажми меня").clicked() {
                self.clicks += 1;
            }
            ui.label(format!("Кнопку нажали {} раз", self.clicks));

            ui.separator();
            ui.label("2. Чекбокс:");
            ui.checkbox(&mut self.checkbox, "Включить опцию");
            ui.label(format!("Состояние: {}", self.checkbox));

            ui.separator();
            ui.label("3. Радио-кнопки:");
            ui.horizontal(|ui| {
                ui.radio_value(&mut self.radio, 1, "Вариант 1");
                ui.radio_value(&mut self.radio, 2, "Вариант 2");
                ui.radio_value(&mut self.radio, 3, "Вариант 3");
            });
            ui.label(format!("Выбрано: {}", self.radio));

            ui.separator();
            ui.label("4. Слайдер:");
            ui.add(egui::Slider::new(&mut self.slider_value, 0.0..=100.0).text("Значение"));
            ui.label(format!("Текущее значение: {:.2}", self.slider_value));

            ui.separator();
            ui.label("5. Поле ввода:");
            ui.text_edit_singleline(&mut self.text_input);
            ui.label(format!("Ты ввёл: {}", self.text_input));

            ui.separator();
            ui.label("6. Выпадающий список (ComboBox):");
            egui::ComboBox::from_label("Выбор опции")
                .selected_text(&self.combo_choice)
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut self.combo_choice, "Первый".to_string(), "Первый");
                    ui.selectable_value(&mut self.combo_choice, "Второй".to_string(), "Второй");
                    ui.selectable_value(&mut self.combo_choice, "Третий".to_string(), "Третий");
                });
            ui.label(format!("Выбрано: {}", self.combo_choice));

            ui.separator();
            ui.label("7. Текстовое поле многострочное:");
            ui.text_edit_multiline(&mut self.text_input);
        });
    }
}
