use eframe::egui;
use egui::{
    Color32, Layout, Margin, RichText, Sense, Stroke, TextEdit, Vec2,
};
use egui_plot::{Bar, BarChart, Line, Plot, PlotPoints};

const BG: Color32 = Color32::from_rgb(10, 14, 23);
const SIDEBAR: Color32 = Color32::from_rgb(14, 19, 30);
const CARD: Color32 = Color32::from_rgb(20, 27, 41);
const HOVER: Color32 = Color32::from_rgb(28, 37, 56);
const BORDER: Color32 = Color32::from_rgb(35, 46, 68);
const ACCENT: Color32 = Color32::from_rgb(99, 102, 241);
const GREEN: Color32 = Color32::from_rgb(52, 211, 153);
const RED: Color32 = Color32::from_rgb(248, 113, 113);
const AMBER: Color32 = Color32::from_rgb(251, 191, 36);
const BLUE: Color32 = Color32::from_rgb(96, 165, 250);
const TEXT: Color32 = Color32::from_rgb(226, 232, 240);
const MUTED: Color32 = Color32::from_rgb(148, 163, 184);

#[derive(Clone, Copy, PartialEq, Eq)]
enum Page {
    Ringkasan,
    Transaksi,
    Analitik,
    Anggaran,
}

impl Page {
    const ALL: [Page; 4] = [Self::Ringkasan, Self::Transaksi, Self::Analitik, Self::Anggaran];

    fn label(self) -> &'static str {
        match self {
            Self::Ringkasan => "Ringkasan",
            Self::Transaksi => "Transaksi",
            Self::Analitik => "Analitik",
            Self::Anggaran => "Anggaran",
        }
    }

    fn glyph(self) -> &'static str {
        match self {
            Self::Ringkasan => "[=]",
            Self::Transaksi => "[~]",
            Self::Analitik => "[/]",
            Self::Anggaran => "[*]",
        }
    }

    fn title(self) -> &'static str {
        match self {
            Self::Ringkasan => "Ringkasan Keuangan",
            Self::Transaksi => "Daftar Transaksi",
            Self::Analitik => "Analitik Arus Kas",
            Self::Anggaran => "Anggaran Bulanan",
        }
    }
}

#[derive(Clone, Copy)]
struct Day {
    income: f64,
    expense: f64,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Income,
    Expense,
}

#[derive(Clone, Copy)]
struct Txn {
    date: &'static str,
    name: &'static str,
    category: &'static str,
    amount: f64,
    kind: Kind,
}

const TXNS: [Txn; 9] = [
    Txn { date: "28 Nov", name: "Gaji Bulanan", category: "Pendapatan", amount: 12_500_000.0, kind: Kind::Income },
    Txn { date: "28 Nov", name: "Sewa Apartemen", category: "Perumahan", amount: 4_200_000.0, kind: Kind::Expense },
    Txn { date: "27 Nov", name: "Proyek Desain", category: "Freelance", amount: 3_750_000.0, kind: Kind::Income },
    Txn { date: "27 Nov", name: "Supermarket", category: "Belanja", amount: 865_000.0, kind: Kind::Expense },
    Txn { date: "26 Nov", name: "Kopi & Sarapan", category: "Makanan", amount: 78_000.0, kind: Kind::Expense },
    Txn { date: "26 Nov", name: "Top up investasi", category: "Tabungan", amount: 2_000_000.0, kind: Kind::Expense },
    Txn { date: "25 Nov", name: "Jual perangkat lama", category: "Lainnya", amount: 1_450_000.0, kind: Kind::Income },
    Txn { date: "25 Nov", name: "Bensin", category: "Transportasi", amount: 240_000.0, kind: Kind::Expense },
    Txn { date: "24 Nov", name: "Langganan software", category: "Utilitas", amount: 329_000.0, kind: Kind::Expense },
];

const BUDGETS: [(&str, f64, f64, Color32); 4] = [
    ("Belanja", 4_000_000.0, 2_860_000.0, BLUE),
    ("Makanan", 2_500_000.0, 1_940_000.0, AMBER),
    ("Transportasi", 1_500_000.0, 610_000.0, GREEN),
    ("Hiburan", 1_200_000.0, 1_080_000.0, RED),
];

fn dummy_days(seed: u64) -> Vec<Day> {
    let mut state = seed;
    let mut next = || {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        ((state >> 33) % 10_000) as f64 / 10_000.0
    };

    (0..30)
        .map(|i| {
            let a = next();
            let b = next();
            let income = 2_300_000.0 + a * 1_900_000.0 + if i % 7 == 0 { 3_200_000.0 } else { 0.0 };
            let expense = 1_400_000.0 + b * 2_300_000.0 + if i % 9 == 0 { 1_100_000.0 } else { 0.0 };
            Day { income, expense }
        })
        .collect()
}

fn rupiah(value: f64) -> String {
    let negative = value < 0.0;
    let digits = (value.abs().round() as u64).to_string();
    let mut out = String::from("Rp");
    if negative {
        out.push('-');
    }
    for (i, c) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i) % 3 == 0 {
            out.push('.');
        }
        out.push(c);
    }
    out
}

fn setup_style(ctx: &egui::Context) {
    ctx.set_theme(egui::Theme::Dark);
    ctx.all_styles_mut(|style| {
        style.visuals.panel_fill = BG;
        style.visuals.window_fill = SIDEBAR;
        style.visuals.extreme_bg_color = CARD;
        style.visuals.faint_bg_color = CARD;
        style.visuals.hyperlink_color = ACCENT;
        style.visuals.window_corner_radius = 12.0.into();
        style.visuals.widgets.noninteractive.bg_fill = SIDEBAR;
        style.visuals.widgets.inactive.bg_fill = CARD;
        style.visuals.widgets.hovered.bg_fill = HOVER;
        style.visuals.widgets.active.bg_fill = ACCENT;
        style.visuals.widgets.inactive.fg_stroke.color = TEXT;
        style.visuals.widgets.hovered.fg_stroke.color = TEXT;
        style.visuals.widgets.active.fg_stroke.color = Color32::WHITE;
        style.visuals.selection.bg_fill = ACCENT;
        style.spacing.item_spacing = egui::vec2(12.0, 10.0);
        style.spacing.window_margin = Margin::same(16);
        style.spacing.button_padding = egui::vec2(12.0, 7.0);
    });
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::viewport::ViewportBuilder::default()
            .with_title("FinDash - Dashboard Keuangan")
            .with_inner_size([1280.0, 840.0])
            .with_min_inner_size([940.0, 640.0]),
        centered: true,
        ..Default::default()
    };

    eframe::run_native(
        "findash",
        options,
        Box::new(|cc| {
            setup_style(&cc.egui_ctx);
            Ok(Box::new(FinanceApp::new()))
        }),
    )
}

struct FinanceApp {
    days: Vec<Day>,
    seed: u64,
    page: Page,
    query: String,
}

impl FinanceApp {
    fn new() -> Self {
        Self {
            days: dummy_days(42),
            seed: 42,
            page: Page::Ringkasan,
            query: String::new(),
        }
    }

    fn card(ui: &mut egui::Ui, add_contents: impl FnOnce(&mut egui::Ui)) {
        egui::Frame::new()
            .fill(CARD)
            .stroke(Stroke::new(1.0, BORDER))
            .corner_radius(14.0)
            .inner_margin(Margin::same(16))
            .show(ui, add_contents);
    }

    fn sidebar(&mut self, ui: &mut egui::Ui) {
        egui::Panel::left("sidebar")
            .exact_size(214.0)
            .resizable(false)
            .show(ui, |ui| {
                ui.add_space(18.0);
                ui.horizontal(|ui| {
                    egui::Frame::new()
                        .fill(ACCENT)
                        .corner_radius(10.0)
                        .inner_margin(Margin::same(7))
                        .show(ui, |ui| {
                            ui.colored_label(Color32::WHITE, RichText::new("F").strong().size(20.0));
                        });
                    ui.add_space(6.0);
                    ui.vertical(|ui| {
                        ui.label(RichText::new("FinDash").strong().size(17.0));
                        ui.label(RichText::new("Keuangan harian").color(MUTED).small());
                    });
                });

                ui.add_space(26.0);
                ui.label(RichText::new("MENU").color(MUTED).small().strong());
                ui.add_space(6.0);

                for page in Page::ALL {
                    let active = self.page == page;
                    let button = egui::Button::new(
                        RichText::new(format!("{}   {}", page.glyph(), page.label()))
                            .size(14.0)
                            .color(if active { Color32::WHITE } else { MUTED }),
                    )
                    .fill(if active { ACCENT } else { Color32::TRANSPARENT })
                    .corner_radius(10.0)
                    .min_size(Vec2::new(178.0, 40.0));
                    if ui.add(button).clicked() {
                        self.page = page;
                    }
                }

                ui.with_layout(Layout::bottom_up(egui::Align::LEFT), |ui| {
                    ui.colored_label(MUTED, RichText::new("Versi 0.1.0").small());
                    ui.colored_label(MUTED, RichText::new("Data dummy").small());
                    ui.separator();
                });
            });
    }

    fn header(&mut self, ui: &mut egui::Ui) {
        egui::Panel::top("header")
            .exact_size(72.0)
            .show(ui, |ui| {
                ui.horizontal_centered(|ui| {
                    ui.heading(RichText::new(self.page.title()).strong().size(21.0));
                    ui.add_space(10.0);
                    ui.label(RichText::new("Rabu, 28 November 2026").color(MUTED).small());

                    ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                        let avatar = egui::Frame::new()
                            .fill(HOVER)
                            .corner_radius(18.0)
                            .inner_margin(Margin::same(9))
                            .show(ui, |ui| {
                                ui.colored_label(Color32::WHITE, RichText::new("AR").strong().size(13.0));
                            });
                        avatar.response.on_hover_text("Akun dummy");

                        ui.add_space(8.0);
                        if ui
                            .add(
                                egui::Button::new(RichText::new("Segarkan").size(13.0))
                                    .corner_radius(8.0),
                            )
                            .clicked()
                        {
                            self.seed = self.seed.wrapping_add(1);
                            self.days = dummy_days(self.seed);
                        }

                        ui.add_space(8.0);
                        ui.add(
                            TextEdit::singleline(&mut self.query)
                                .hint_text("Cari transaksi...")
                                .desired_width(190.0),
                        );
                    });
                });
            });
    }

    fn kpi_cards(&self, ui: &mut egui::Ui) {
        let income: f64 = self.days.iter().map(|d| d.income).sum();
        let expense: f64 = self.days.iter().map(|d| d.expense).sum();
        let balance = 48_750_000.0 + income - expense;
        let today = self.days.last().copied().unwrap_or(Day { income: 0.0, expense: 0.0 });
        let saving = income - expense;

        let cards = [
            ("Saldo saat ini", rupiah(balance), GREEN, "+12,4% dari bulan lalu"),
            ("Pemasukan 30 hari", rupiah(income), GREEN, "Rata-rata harian"),
            ("Pengeluaran 30 hari", rupiah(expense), RED, "Rata-rata harian"),
            ("Hari ini", rupiah(today.income - today.expense), BLUE, "Pemasukan - pengeluaran"),
        ];

        ui.columns(4, |columns| {
            for (column, (title, value, color, note)) in columns.iter_mut().zip(cards) {
                Self::card(column, |ui| {
                    ui.label(RichText::new(title).color(MUTED).small());
                    ui.add_space(6.0);
                    ui.label(RichText::new(value).size(19.0).strong());
                    ui.add_space(5.0);
                    ui.horizontal(|ui| {
                        ui.colored_label(color, RichText::new("●").small());
                        ui.label(RichText::new(note).color(MUTED).small());
                    });
                });
            }
        });

        ui.add_space(10.0);
        Self::card(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("Tabungan bersih 30 hari").color(MUTED).small());
                ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(RichText::new(rupiah(saving)).strong().color(if saving >= 0.0 { GREEN } else { RED }));
                });
            });
        });
    }

    fn cashflow_chart(&self, ui: &mut egui::Ui) {
        Self::card(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("Arus kas harian").strong().size(16.0));
                ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.colored_label(RED, RichText::new("● Pengeluaran").small());
                    ui.colored_label(GREEN, RichText::new("● Pemasukan").small());
                });
            });
            ui.add_space(8.0);

            let income_bars: Vec<Bar> = self
                .days
                .iter()
                .enumerate()
                .map(|(i, day)| {
                    Bar::new(i as f64 + 1.0, day.income)
                        .name(format!("Hari {}", i + 1))
                        .fill(GREEN)
                        .width(0.42)
                })
                .collect();
            let expense_points: PlotPoints = self
                .days
                .iter()
                .enumerate()
                .map(|(i, day)| [i as f64 + 1.0, day.expense])
                .collect();

            Plot::new("cashflow")
                .height(244.0)
                .allow_boxed_zoom(false)
                .x_axis_label("Hari")
                .y_axis_label("Juta Rupiah")
                .x_axis_formatter(|mark, _| format!("{:.0}", mark.value))
                .y_axis_formatter(|mark, _| format!("{:.1}", mark.value / 1_000_000.0))
                .show(ui, |plot_ui| {
                    plot_ui.bar_chart(BarChart::new("Pemasukan", income_bars).color(GREEN).width(0.42));
                    plot_ui.line(Line::new("Pengeluaran", expense_points).color(RED).width(2.0));
                });
        });
    }

    fn category_panel(&self, ui: &mut egui::Ui) {
        Self::card(ui, |ui| {
            ui.label(RichText::new("Komposisi pengeluaran").strong().size(16.0));
            ui.add_space(12.0);
            let rows = [
                ("Belanja", 0.34, BLUE),
                ("Perumahan", 0.27, ACCENT),
                ("Makanan", 0.19, AMBER),
                ("Transportasi", 0.12, GREEN),
                ("Lainnya", 0.08, RED),
            ];
            for (name, portion, color) in rows {
                ui.horizontal(|ui| {
                    ui.colored_label(color, RichText::new("●").small());
                    ui.label(RichText::new(name).size(13.0));
                    ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(RichText::new(format!("{:.0}%", portion * 100.0)).color(MUTED).small());
                    });
                });
                let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 8.0), Sense::hover());
                ui.painter().rect_filled(rect, 4.0, HOVER);
                let mut filled = rect;
                filled.set_width(rect.width() * portion);
                ui.painter().rect_filled(filled, 4.0, color);
                ui.add_space(10.0);
            }
        });
    }

    fn transaction_rows<'a>(ui: &mut egui::Ui, rows: impl Iterator<Item = &'a Txn>) {
        egui::Grid::new("transactions")
            .num_columns(4)
            .striped(true)
            .show(ui, |ui| {
                ui.label(RichText::new("TANGGAL").color(MUTED).small().strong());
                ui.label(RichText::new("KETERANGAN").color(MUTED).small().strong());
                ui.label(RichText::new("KATEGORI").color(MUTED).small().strong());
                ui.label(RichText::new("JUMLAH").color(MUTED).small().strong());
                ui.end_row();

                for txn in rows {
                    ui.label(RichText::new(txn.date).color(MUTED).small());
                    ui.label(RichText::new(txn.name).size(13.0));
                    ui.label(RichText::new(txn.category).color(MUTED).small());
                    let sign = if txn.kind == Kind::Income { "+" } else { "-" };
                    let color = if txn.kind == Kind::Income { GREEN } else { RED };
                    ui.label(RichText::new(format!("{}{}", sign, rupiah(txn.amount))).color(color).size(13.0).strong());
                    ui.end_row();
                }
            });
    }

    fn recent_transactions(&self, ui: &mut egui::Ui) {
        Self::card(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("Transaksi terbaru").strong().size(16.0));
                ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.colored_label(ACCENT, RichText::new("Lihat semua ->").small());
                });
            });
            ui.add_space(8.0);
            Self::transaction_rows(ui, TXNS.iter().take(6));
        });
    }

    fn budget_page(ui: &mut egui::Ui) {
        Self::card(ui, |ui| {
            ui.label(RichText::new("Pemakaian anggaran").strong().size(16.0));
            ui.add_space(12.0);
            for (name, limit, spent, color) in BUDGETS {
                let ratio = (spent / limit).min(1.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new(name).strong().size(13.0));
                    ui.with_layout(Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(RichText::new(format!("{} / {}", rupiah(spent), rupiah(limit))).color(MUTED).small());
                    });
                });
                let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 12.0), Sense::hover());
                ui.painter().rect_filled(rect, 6.0, HOVER);
                let mut filled = rect;
                filled.set_width(rect.width() * ratio as f32);
                ui.painter().rect_filled(filled, 6.0, color);
                ui.add_space(14.0);
            }
        });
    }
}

impl eframe::App for FinanceApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.sidebar(ui);
        self.header(ui);

        egui::CentralPanel::default().show(ui, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.add_space(4.0);
                match self.page {
                    Page::Ringkasan => {
                        self.kpi_cards(ui);
                        ui.add_space(14.0);
                        ui.columns(2, |columns| {
                            self.cashflow_chart(&mut columns[0]);
                            self.category_panel(&mut columns[1]);
                        });
                        ui.add_space(14.0);
                        self.recent_transactions(ui);
                    }
                    Page::Transaksi => {
                        let query = self.query.to_lowercase();
                        let filtered: Vec<Txn> = TXNS
                            .iter()
                            .copied()
                            .filter(|txn| {
                                query.is_empty()
                                    || txn.name.to_lowercase().contains(query.as_str())
                                    || txn.category.to_lowercase().contains(query.as_str())
                            })
                            .collect();
                        Self::card(ui, |ui| {
                            ui.label(RichText::new(format!("{} transaksi ditemukan", filtered.len())).color(MUTED).small());
                            ui.add_space(8.0);
                            egui::ScrollArea::vertical().max_height(520.0).show(ui, |ui| {
                                egui::Grid::new("all_transactions")
                                    .num_columns(4)
                                    .striped(true)
                                    .show(ui, |ui| {
                                        ui.label(RichText::new("TANGGAL").color(MUTED).small().strong());
                                        ui.label(RichText::new("KETERANGAN").color(MUTED).small().strong());
                                        ui.label(RichText::new("KATEGORI").color(MUTED).small().strong());
                                        ui.label(RichText::new("JUMLAH").color(MUTED).small().strong());
                                        ui.end_row();
                                        for txn in &filtered {
                                            ui.label(RichText::new(txn.date).color(MUTED).small());
                                            ui.label(RichText::new(txn.name).size(13.0));
                                            ui.label(RichText::new(txn.category).color(MUTED).small());
                                            let color = if txn.kind == Kind::Income { GREEN } else { RED };
                                            let sign = if txn.kind == Kind::Income { "+" } else { "-" };
                                            ui.label(RichText::new(format!("{}{}", sign, rupiah(txn.amount))).color(color).size(13.0).strong());
                                            ui.end_row();
                                        }
                                    });
                            });
                        });
                    }
                    Page::Analitik => {
                        self.cashflow_chart(ui);
                        ui.add_space(14.0);
                        self.category_panel(ui);
                    }
                    Page::Anggaran => {
                        Self::card(ui, |ui| {
                            ui.label(RichText::new("Ringkasan anggaran").color(MUTED).small());
                            let limit: f64 = BUDGETS.iter().map(|b| b.1).sum();
                            let spent: f64 = BUDGETS.iter().map(|b| b.2).sum();
                            ui.label(RichText::new(rupiah(spent)).strong().size(22.0));
                            ui.label(RichText::new(format!("dari {}", rupiah(limit))).color(MUTED).small());
                        });
                        ui.add_space(14.0);
                        Self::budget_page(ui);
                    }
                }
                ui.add_space(20.0);
            });
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_rupiah() {
        assert_eq!(rupiah(1_234_567.0), "Rp1.234.567");
        assert_eq!(rupiah(0.0), "Rp0");
        assert_eq!(rupiah(-250_000.0), "Rp-250.000");
    }

    #[test]
    fn dummy_data_is_stable_and_valid() {
        let first = dummy_days(42);
        let second = dummy_days(42);
        assert_eq!(first.len(), 30);
        assert_eq!(first[0].income, second[0].income);
        assert!(first.iter().all(|d| d.income > 0.0 && d.expense > 0.0));
    }
}
