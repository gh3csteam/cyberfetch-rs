use ratatui::{
    layout::{Alignment, Constraint, Direction, Layout, Margin},
    style::{Color, Style, Stylize},
    text::Line,
    widgets::{Block, BorderType, LineGauge, Padding, Paragraph},
    Frame,
};

use crate::model::App;

const MUTED: Color = Color::Rgb(60, 70, 85);
const ACCENT: Color = Color::LightCyan;

// --- Helper Functions ---

fn panel(title: &str) -> Block<'static> {
    Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(MUTED)
        .title(Line::from(format!(" {title} ")).fg(ACCENT).bold())
        .bold()
}

fn level_color(per: f32) -> Color {
    match per {
        u if u >= 75.0 => Color::Red,
        u if u >= 30.0 => Color::LightYellow,
        _ => ACCENT,
    }
}

// --- Main Draw Function ---

pub fn draw(frame: &mut Frame, app: &mut App) {
    // Layout setup
    let [header, top, mid, keybinds] =
        Layout::vertical([Constraint::Length(3), Constraint::Fill(1), Constraint::Fill(1), Constraint::Length(3)])
            .areas(frame.area());

    let [logo, mem] = Layout::horizontal([Constraint::Percentage(40), Constraint::Percentage(60)]).areas(top);

    let [data, procceses, ports] =
        Layout::horizontal([Constraint::Percentage(40), Constraint::Percentage(30), Constraint::Percentage(30)])
            .areas(mid);

    let [cpu_graph, diskload, tempo] =
        Layout::horizontal([Constraint::Fill(1), Constraint::Fill(1), Constraint::Fill(1)]).areas(data);

    let [username, systeminfo] = Layout::vertical([Constraint::Length(3), Constraint::Fill(1)]).areas(logo);

    let [ascii_art, info] = Layout::horizontal([Constraint::Percentage(40), Constraint::Percentage(60)]).areas(systeminfo);

    // Header
    let title = Paragraph::new("λ >>_ cyberfetch system monitor _<< λ")
        .block(panel("cyberfetch"))
        .alignment(Alignment::Center)
        .style(ACCENT);

    let user_info = Paragraph::new(format!(">_ {}@{}", app.username.as_str(), app.host_name))
        .block(panel("user"))
        .alignment(Alignment::Center)
        .style(ACCENT);

    // System info
    let info_text = format!(
        "\nOS:  {}\nKernel:  {}\nHost:  {}\nVer:  {}\nCPU Threads:  {}({})\nCpu Model:  {}\nCpu Architecture:  {}\nShell:  {}",
        app.system_name,
        app.kernel_version,
        app.host_name,
        app.os_version,
        app.core_count,
        app.cpu_usage.len().to_string(),
        app.cpu_model,
        app.cpu_architecture,
        app.shell
    );

    let system_info = Paragraph::new(info_text)
        .block(panel("info").padding(Padding::horizontal(1)))
        .style(ACCENT);

    // CPU
    let cpu_gauge: Vec<LineGauge<'_>> = app
        .cpu_usage
        .iter()
        .enumerate()
        .map(|(i, &usage)| {
            LineGauge::default()
                .ratio((usage / 100.0).clamp(0.0, 1.0) as f64)
                .label(format!("{:>3} {:>3.0}%", i + 1, usage))
                .filled_symbol("█")
                .unfilled_symbol("░")
                .filled_style(level_color(usage))
                .unfilled_style(MUTED)
        })
        .collect();

    let cpu_constraints: Vec<Constraint> = vec![Constraint::Length(1); app.cpu_usage.len()];
    let cpu_chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints(cpu_constraints)
        .split(cpu_graph.inner(Margin::new(1, 1)));

    for (gauge, chunk) in cpu_gauge.into_iter().zip(cpu_chunks.iter()) {
        (*frame).render_widget(gauge, *chunk);
    }

    // Disks
    let disks_str: String = app
        .disks.rl_disks
        .iter()
        .map(|f| {
            let used = f.total_space - f.available_space;
            let used_per = if f.total_space > 0 {
                ((used as f64 / f.total_space as f64) * 100.0).round()
            } else {
                0.0
            };
            format!(
                "\n{} ({})  {{\n{}/{} GB ({}%)\nread {:?}\nwrite {:?}\n}}",
                f.mount_point,
                f.file_system,
                used / (1024 * 1024 * 1024),
                f.total_space / (1024 * 1024 * 1024),
                used_per,
                f.usage.read_bytes,
                f.usage.written_bytes
            )
        })
        .collect();

    let test_disks = Paragraph::new(disks_str)
        .block(panel("disks"))
        .style(ACCENT)
        .alignment(Alignment::Left);

    // Memory
    let ram_gb = app.ram_used as f64 / (1024.0 * 1024.0 * 1024.0);
    let ram_max = app.total_ram as f64 / (1024.0 * 1024.0 * 1024.0);
    let ram_text = format!("memory usage - {:.1}/{:.1} GB", ram_gb, ram_max);

    let ram_info = Paragraph::new(ram_text)
        .block(panel("memory").padding(Padding {
            left: 5,
            right: 5,
            top: 15,
            bottom: 1,
        }))
        .style(ACCENT)
        .alignment(Alignment::Center);

    // --- RENDER SECTION ---

    // system renders
    (*frame).render_widget(title, header);
    (*frame).render_widget(system_info, info);
    (*frame).render_widget(ram_info, mem);
    (*frame).render_widget(panel("system"), logo);
    (*frame).render_widget(user_info, username);
    (*frame).render_widget(panel("ascii_art"), ascii_art);

    // cpu renders
    (*frame).render_widget(panel("Cpu graph"), cpu_graph);

    // disk renders
    (*frame).render_widget(test_disks, diskload);

    // temperature renders
    (*frame).render_widget(panel("temperature"), tempo);

    // processes renders
    (*frame).render_widget(panel("processes"), procceses);

    // net info renders
    (*frame).render_widget(panel("net info"), ports);

    // foot renders
    (*frame).render_widget(
        panel("keybinds").title_bottom(Line::from("q - Quit").right_aligned().fg(ACCENT)),
        keybinds,
    );
}
