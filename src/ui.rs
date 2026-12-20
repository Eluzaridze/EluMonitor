use crate::format;
use crate::gpu::GpuMonitor;
use crate::graph::Graph;
use adw::prelude::*;
use gtk::gio;
use gtk::glib;
use gtk::pango::EllipsizeMode;
use gtk::{Align, Orientation};
use libadwaita as adw;
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;
use sysinfo::{Components, Disks, Networks, ProcessesToUpdate, System};

const CPU_COLOR: (f64, f64, f64) = (0.208, 0.518, 0.894);
const MEM_COLOR: (f64, f64, f64) = (0.129, 0.741, 0.706);
const GPU_COLOR: (f64, f64, f64) = (0.569, 0.255, 0.675);
const DOWN_COLOR: (f64, f64, f64) = (0.180, 0.761, 0.494);
const UP_COLOR: (f64, f64, f64) = (0.937, 0.631, 0.157);

struct Monitor {
    system: System,
    networks: Networks,
    disks: Disks,
    components: Components,
    gpu: GpuMonitor,
    tick: u64,
    net_down: f64,
    net_up: f64,
    net_total_down: u64,
    net_total_up: u64,
}

impl Monitor {
    fn new() -> Self {
        let system = System::new_all();
        let networks = Networks::new_with_refreshed_list();
        let disks = Disks::new_with_refreshed_list();
        let components = Components::new_with_refreshed_list();
        Self {
            system: system.expect("failed to read system information"),
            networks: networks.expect("failed to read network information"),
            disks: disks.expect("failed to read disk information"),
            components: components.expect("failed to read sensor information"),
            gpu: GpuMonitor::new(),
            tick: 0,
            net_down: 0.0,
            net_up: 0.0,
            net_total_down: 0,
            net_total_up: 0,
        }
    }

    fn refresh(&mut self) {
        self.tick += 1;
        self.system.refresh_cpu_usage();
        self.system.refresh_memory();
        self.networks.refresh(true);
        self.disks.refresh(true);
        self.components.refresh(true);

        if self.tick.is_multiple_of(2) {
            self.system.refresh_processes(ProcessesToUpdate::All, true);
        }

        let mut down = 0_u64;
        let mut up = 0_u64;
        let mut total_down = 0_u64;
        let mut total_up = 0_u64;
        for (name, data) in &self.networks {
            if name == "lo" {
                continue;
            }
            down = down.saturating_add(data.received());
            up = up.saturating_add(data.transmitted());
            total_down = total_down.saturating_add(data.total_received());
            total_up = total_up.saturating_add(data.total_transmitted());
        }
        self.net_down = down as f64;
        self.net_up = up as f64;
        self.net_total_down = total_down;
        self.net_total_up = total_up;
    }
}

struct DiskRow {
    root: gtk::Box,
    name: gtk::Label,
    detail: gtk::Label,
    bar: gtk::ProgressBar,
    usage: gtk::Label,
}

struct SensorChip {
    root: gtk::Box,
    name: gtk::Label,
    temp: gtk::Label,
}

struct ProcessRow {
    row: adw::ActionRow,
    cpu: gtk::Label,
    mem: gtk::Label,
}

fn label(text: &str) -> gtk::Label {
    let label = gtk::Label::new(Some(text));
    label.set_xalign(0.0);
    label
}

fn dim_label(text: &str) -> gtk::Label {
    let label = label(text);
    label.add_css_class("dim-label");
    label
}

fn progress_bar() -> gtk::ProgressBar {
    let bar = gtk::ProgressBar::new();
    bar.set_show_text(false);
    bar.set_height_request(8);
    bar.set_hexpand(true);
    bar
}

fn card(title: &str) -> (gtk::Box, gtk::Box) {
    let outer = gtk::Box::new(Orientation::Vertical, 0);
    outer.add_css_class("card");
    outer.add_css_class("monitor-card");
    outer.set_hexpand(true);

    let inner = gtk::Box::new(Orientation::Vertical, 10);
    inner.set_hexpand(true);

    let title_label = label(title);
    title_label.add_css_class("title-3");
    inner.append(&title_label);
    outer.append(&inner);

    (outer, inner)
}

fn info_cell(caption: &str) -> (gtk::Box, gtk::Label) {
    let cell = gtk::Box::new(Orientation::Vertical, 2);
    cell.set_hexpand(true);

    let caption = dim_label(caption);
    caption.add_css_class("caption");

    let value = label("—");
    value.add_css_class("title-4");
    value.set_ellipsize(EllipsizeMode::End);

    cell.append(&caption);
    cell.append(&value);
    (cell, value)
}

fn stat_cell(caption: &str) -> (gtk::Box, gtk::Label) {
    let cell = gtk::Box::new(Orientation::Vertical, 2);
    cell.set_hexpand(true);

    let caption = dim_label(caption);
    caption.add_css_class("caption");

    let value = label("—");
    value.add_css_class("title-4");

    cell.append(&caption);
    cell.append(&value);
    (cell, value)
}

fn scrolled(child: &impl IsA<gtk::Widget>) -> gtk::ScrolledWindow {
    let scrolled = gtk::ScrolledWindow::new();
    scrolled.set_policy(gtk::PolicyType::Never, gtk::PolicyType::Automatic);
    scrolled.set_hexpand(true);
    scrolled.set_vexpand(true);
    scrolled.set_child(Some(child));
    scrolled
}

fn make_disk_row() -> DiskRow {
    let root = gtk::Box::new(Orientation::Vertical, 4);
    root.set_hexpand(true);

    let head = gtk::Box::new(Orientation::Horizontal, 8);
    head.set_hexpand(true);

    let name = label("");
    name.add_css_class("title-4");
    name.set_hexpand(true);
    name.set_ellipsize(EllipsizeMode::End);

    let usage = dim_label("");
    usage.set_xalign(1.0);

    head.append(&name);
    head.append(&usage);

    let detail = dim_label("");
    detail.add_css_class("caption");
    detail.set_ellipsize(EllipsizeMode::End);

    let bar = progress_bar();

    root.append(&head);
    root.append(&detail);
    root.append(&bar);

    DiskRow {
        root,
        name,
        detail,
        bar,
        usage,
    }
}

fn sync_storage(
    storage_box: &gtk::Box,
    rows: &mut Vec<DiskRow>,
    empty: &gtk::Label,
    disks: &Disks,
) {
    let list: Vec<&sysinfo::Disk> = disks
        .iter()
        .filter(|disk| disk.total_space() > 0)
        .take(6)
        .collect();

    empty.set_visible(list.is_empty());

    if rows.len() != list.len() {
        while let Some(child) = storage_box.first_child() {
            storage_box.remove(&child);
        }
        rows.clear();
        for _ in &list {
            let row = make_disk_row();
            storage_box.append(&row.root);
            rows.push(row);
        }
    }

    for (row, disk) in rows.iter().zip(list.iter()) {
        let mount = disk.mount_point().display().to_string();
        let fs = disk.file_system().to_string_lossy();
        let device = disk.name().to_string_lossy();

        row.name.set_label(&mount);
        row.detail.set_label(&format!("{fs} • {device}"));

        let total = disk.total_space();
        let available = disk.available_space();
        let used = total.saturating_sub(available);
        let fraction = if total > 0 {
            used as f64 / total as f64
        } else {
            0.0
        };

        row.bar.set_fraction(fraction.clamp(0.0, 1.0));
        row.usage.set_label(&format!(
            "{} / {} ({})",
            format::bytes(used),
            format::bytes(total),
            format::percent(fraction * 100.0)
        ));
    }
}

fn make_sensor_chip() -> SensorChip {
    let root = gtk::Box::new(Orientation::Vertical, 2);
    root.add_css_class("sensor-chip");
    root.set_size_request(140, -1);
    root.set_hexpand(true);

    let temp = label("—");
    temp.add_css_class("metric-medium");
    temp.set_halign(Align::Start);

    let name = dim_label("");
    name.add_css_class("caption");
    name.set_ellipsize(EllipsizeMode::End);
    name.set_max_width_chars(18);

    root.append(&temp);
    root.append(&name);

    SensorChip { root, name, temp }
}

fn sync_sensors(
    sensor_box: &gtk::FlowBox,
    chips: &mut Vec<SensorChip>,
    empty: &gtk::Label,
    components: &Components,
) {
    let list: Vec<&sysinfo::Component> = components
        .iter()
        .filter(|component| component.temperature().is_some())
        .take(8)
        .collect();

    empty.set_visible(list.is_empty());

    if chips.len() != list.len() {
        while let Some(child) = sensor_box.first_child() {
            sensor_box.remove(&child);
        }
        chips.clear();
        for _ in &list {
            let chip = make_sensor_chip();
            sensor_box.insert(&chip.root, -1);
            chips.push(chip);
        }
    }

    for (chip, component) in chips.iter().zip(list.iter()) {
        let temperature = component.temperature().unwrap_or(0.0);
        chip.temp.set_label(&format!("{temperature:.0}°C"));
        chip.name.set_label(component.label());
    }
}

fn make_process_row() -> ProcessRow {
    let row = adw::ActionRow::new();
    row.set_title("—");

    let cpu = label("");
    cpu.set_width_chars(7);
    cpu.set_xalign(1.0);
    cpu.add_css_class("numeric");

    let mem = dim_label("");
    mem.set_width_chars(10);
    mem.set_xalign(1.0);
    mem.add_css_class("numeric");

    row.add_suffix(&cpu);
    row.add_suffix(&mem);

    ProcessRow { row, cpu, mem }
}

fn update_processes(rows: &[ProcessRow], system: &System) {
    let mut processes: Vec<&sysinfo::Process> = system.processes().values().collect();
    processes.sort_by(|a, b| {
        b.cpu_usage()
            .total_cmp(&a.cpu_usage())
            .then_with(|| b.memory().cmp(&a.memory()))
    });

    for (index, row) in rows.iter().enumerate() {
        if let Some(process) = processes.get(index) {
            let name = process.name().to_string_lossy();
            row.row.set_title(&name);
            row.row
                .set_subtitle(&format!("PID {}", process.pid().as_u32()));
            row.cpu.set_label(&format!("{:.1}%", process.cpu_usage()));
            row.mem.set_label(&format::bytes(process.memory()));
        } else {
            row.row.set_title("—");
            row.row.set_subtitle("");
            row.cpu.set_label("");
            row.mem.set_label("");
        }
    }
}

pub fn build_ui(app: &adw::Application) {
    let monitor = Rc::new(RefCell::new(Monitor::new()));

    let (cpu_model_text, cpu_threads, physical_cores, os_text, gpu_name_initial) = {
        let state = monitor.borrow();
        let cpus = state.system.cpus();
        let cpu_model = cpus
            .first()
            .map(|cpu| cpu.brand().to_string())
            .unwrap_or_else(|| "Unknown CPU".to_string());
        let os = format!(
            "{} {}",
            System::name().unwrap_or_else(|_| "Linux".to_string()),
            System::os_version().unwrap_or_default()
        );
        let os = os.trim().to_string();
        (
            cpu_model,
            cpus.len(),
            System::physical_core_count().unwrap_or(0),
            os,
            state
                .gpu
                .name()
                .map(str::to_string)
                .unwrap_or_else(|| "NVIDIA GPU not detected".to_string()),
        )
    };

    let provider = gtk::CssProvider::new();
    provider.load_from_data(
        r#"
        .monitor-card {
            padding: 18px 20px 20px 20px;
            border-radius: 16px;
        }
        .metric-large {
            font-size: 26px;
            font-weight: 800;
        }
        .metric-medium {
            font-size: 18px;
            font-weight: 700;
        }
        .net-down {
            color: #2ec27e;
            font-weight: 700;
        }
        .net-up {
            color: #e5a50a;
            font-weight: 700;
        }
        .graph {
            border-radius: 10px;
        }
        .sensor-chip {
            padding: 10px 12px;
            border-radius: 12px;
            background-color: alpha(currentColor, 0.06);
        }
        "#,
    );
    if let Some(display) = gtk::gdk::Display::default() {
        gtk::style_context_add_provider_for_display(
            &display,
            &provider,
            gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
    }

    let window = adw::ApplicationWindow::builder()
        .application(app)
        .title("EluMonitor")
        .default_width(1120)
        .default_height(820)
        .width_request(760)
        .height_request(560)
        .build();

    let about_action = gio::SimpleAction::new("about", None);
    let window_for_about = window.clone();
    about_action.connect_activate(move |_, _| {
        let about = adw::AboutDialog::builder()
            .application_name("EluMonitor")
            .application_icon("io.github.eluzaridze.EluMonitor")
            .developer_name("Eluzaridze")
            .version(env!("CARGO_PKG_VERSION"))
            .comments("A modern Linux system monitor built with Rust, GTK4 and libadwaita.")
            .build();
        about.present(Some(&window_for_about));
    });
    window.add_action(&about_action);

    let menu = gio::Menu::new();
    menu.append(Some("About EluMonitor"), Some("win.about"));

    let menu_button = gtk::MenuButton::new();
    menu_button.set_icon_name("open-menu-symbolic");
    menu_button.set_tooltip_text(Some("Main menu"));
    menu_button.set_menu_model(Some(&menu));

    let header = adw::HeaderBar::new();
    header.set_title_widget(Some(&adw::WindowTitle::new(
        "EluMonitor",
        "Linux System Monitor",
    )));
    header.pack_end(&menu_button);

    let stack = adw::ViewStack::new();
    stack.set_hexpand(true);
    stack.set_vexpand(true);

    let switcher = adw::ViewSwitcher::new();
    switcher.set_stack(Some(&stack));
    switcher.set_policy(adw::ViewSwitcherPolicy::Wide);

    let switcher_wrap = gtk::Box::new(Orientation::Horizontal, 0);
    switcher_wrap.set_halign(Align::Center);
    switcher_wrap.set_margin_top(12);
    switcher_wrap.set_margin_bottom(4);
    switcher_wrap.append(&switcher);

    let overview_content = gtk::Box::new(Orientation::Vertical, 18);
    overview_content.set_margin_top(18);
    overview_content.set_margin_bottom(26);
    overview_content.set_margin_start(18);
    overview_content.set_margin_end(18);

    // System card
    let (system_card, system_inner) = card("System");
    let system_grid = gtk::Grid::new();
    system_grid.set_column_spacing(24);
    system_grid.set_row_spacing(14);
    system_grid.set_column_homogeneous(true);
    system_grid.set_hexpand(true);

    let (host_cell, host_value) = info_cell("Hostname");
    let (os_cell, os_value) = info_cell("Operating system");
    let (kernel_cell, kernel_value) = info_cell("Kernel");
    let (uptime_cell, uptime_value) = info_cell("Uptime");

    host_value.set_label(&System::host_name().unwrap_or_else(|_| "Unknown".to_string()));
    os_value.set_label(&os_text);
    kernel_value.set_label(&System::kernel_version().unwrap_or_else(|_| "Unknown".to_string()));
    uptime_value.set_label(&format::uptime(System::uptime().unwrap_or(0)));

    system_grid.attach(&host_cell, 0, 0, 1, 1);
    system_grid.attach(&os_cell, 1, 0, 1, 1);
    system_grid.attach(&kernel_cell, 2, 0, 1, 1);
    system_grid.attach(&uptime_cell, 3, 0, 1, 1);
    system_inner.append(&system_grid);
    overview_content.append(&system_card);

    // CPU card
    let (cpu_card, cpu_inner) = card("Processor");
    let cpu_head = gtk::Box::new(Orientation::Horizontal, 12);
    let cpu_name = dim_label(&cpu_model_text);
    cpu_name.set_hexpand(true);
    cpu_name.set_ellipsize(EllipsizeMode::End);
    let cpu_usage = label("—");
    cpu_usage.add_css_class("metric-large");
    cpu_head.append(&cpu_name);
    cpu_head.append(&cpu_usage);
    cpu_inner.append(&cpu_head);

    let cpu_graph = Graph::new(140, Some(100.0), &[CPU_COLOR]);
    cpu_inner.append(&cpu_graph.area);

    let cpu_details = gtk::Box::new(Orientation::Horizontal, 18);
    let cpu_cores = dim_label("");
    let cpu_freq = dim_label("");
    let cpu_load = dim_label("");
    for detail in [&cpu_cores, &cpu_freq, &cpu_load] {
        detail.set_hexpand(true);
        detail.add_css_class("caption");
        cpu_details.append(detail);
    }
    cpu_inner.append(&cpu_details);

    let core_grid = gtk::Grid::new();
    core_grid.set_column_spacing(10);
    core_grid.set_row_spacing(6);
    core_grid.set_column_homogeneous(true);
    core_grid.set_hexpand(true);

    let core_count = cpu_threads.min(24);
    let columns = if core_count > 12 { 8 } else { 6 };
    let mut core_bars: Vec<gtk::LevelBar> = Vec::with_capacity(core_count);
    for index in 0..core_count {
        let cell = gtk::Box::new(Orientation::Vertical, 2);
        cell.set_hexpand(true);

        let name = dim_label(&format!("CPU {index}"));
        name.add_css_class("caption");

        let bar = gtk::LevelBar::new();
        bar.set_min_value(0.0);
        bar.set_max_value(1.0);
        bar.set_value(0.0);
        bar.set_height_request(6);
        bar.set_hexpand(true);

        cell.append(&name);
        cell.append(&bar);
        core_grid.attach(
            &cell,
            (index % columns) as i32,
            (index / columns) as i32,
            1,
            1,
        );
        core_bars.push(bar);
    }
    cpu_inner.append(&core_grid);
    overview_content.append(&cpu_card);

    // Memory + GPU row
    let mid_row = gtk::Box::new(Orientation::Horizontal, 18);
    mid_row.set_homogeneous(true);
    mid_row.set_hexpand(true);

    let (memory_card, memory_inner) = card("Memory");
    let memory_head = gtk::Box::new(Orientation::Horizontal, 12);
    let memory_caption = dim_label("Physical memory");
    memory_caption.set_hexpand(true);
    let memory_percent = label("—");
    memory_percent.add_css_class("metric-large");
    memory_head.append(&memory_caption);
    memory_head.append(&memory_percent);
    memory_inner.append(&memory_head);

    let memory_graph = Graph::new(118, Some(100.0), &[MEM_COLOR]);
    memory_inner.append(&memory_graph.area);

    let memory_bar = progress_bar();
    memory_inner.append(&memory_bar);

    let memory_detail = dim_label("");
    memory_detail.add_css_class("caption");
    memory_inner.append(&memory_detail);

    let swap_head = gtk::Box::new(Orientation::Horizontal, 12);
    let swap_caption = dim_label("Swap");
    swap_caption.set_hexpand(true);
    swap_caption.add_css_class("caption");
    let swap_detail = dim_label("");
    swap_detail.add_css_class("caption");
    swap_head.append(&swap_caption);
    swap_head.append(&swap_detail);
    memory_inner.append(&swap_head);

    let swap_bar = progress_bar();
    memory_inner.append(&swap_bar);

    mid_row.append(&memory_card);

    let (gpu_card, gpu_inner) = card("Graphics");
    let gpu_head = gtk::Box::new(Orientation::Horizontal, 12);
    let gpu_name = dim_label(&gpu_name_initial);
    gpu_name.set_hexpand(true);
    gpu_name.set_ellipsize(EllipsizeMode::End);
    let gpu_usage = label("—");
    gpu_usage.add_css_class("metric-large");
    gpu_head.append(&gpu_name);
    gpu_head.append(&gpu_usage);
    gpu_inner.append(&gpu_head);

    let gpu_graph = Graph::new(118, Some(100.0), &[GPU_COLOR]);
    gpu_inner.append(&gpu_graph.area);

    let vram_head = gtk::Box::new(Orientation::Horizontal, 12);
    let vram_caption = dim_label("VRAM");
    vram_caption.set_hexpand(true);
    vram_caption.add_css_class("caption");
    let gpu_memory_label = dim_label("");
    gpu_memory_label.add_css_class("caption");
    vram_head.append(&vram_caption);
    vram_head.append(&gpu_memory_label);
    gpu_inner.append(&vram_head);

    let gpu_memory_bar = progress_bar();
    gpu_inner.append(&gpu_memory_bar);

    let gpu_stats = gtk::Box::new(Orientation::Horizontal, 16);
    gpu_stats.set_hexpand(true);
    let (gpu_temp_cell, gpu_temp) = stat_cell("Temperature");
    let (gpu_power_cell, gpu_power) = stat_cell("Power");
    let (gpu_fan_cell, gpu_fan) = stat_cell("Fan");
    let (gpu_vram_util_cell, gpu_vram_util) = stat_cell("VRAM load");
    for cell in [
        &gpu_temp_cell,
        &gpu_power_cell,
        &gpu_fan_cell,
        &gpu_vram_util_cell,
    ] {
        gpu_stats.append(cell);
    }
    gpu_inner.append(&gpu_stats);
    mid_row.append(&gpu_card);
    overview_content.append(&mid_row);

    // Network card
    let (network_card, network_inner) = card("Network");
    let network_head = gtk::Box::new(Orientation::Horizontal, 16);
    let network_caption = dim_label("Throughput");
    network_caption.set_hexpand(true);
    let net_down_label = label("↓ 0 B/s");
    net_down_label.add_css_class("net-down");
    let net_up_label = label("↑ 0 B/s");
    net_up_label.add_css_class("net-up");
    network_head.append(&network_caption);
    network_head.append(&net_down_label);
    network_head.append(&net_up_label);
    network_inner.append(&network_head);

    let network_graph = Graph::new(125, None, &[DOWN_COLOR, UP_COLOR]);
    network_inner.append(&network_graph.area);

    let network_detail = dim_label("");
    network_detail.add_css_class("caption");
    network_inner.append(&network_detail);
    overview_content.append(&network_card);

    // Storage + sensors row
    let bottom_row = gtk::Box::new(Orientation::Horizontal, 18);
    bottom_row.set_homogeneous(true);
    bottom_row.set_hexpand(true);

    let (storage_card, storage_inner) = card("Storage");
    let storage_empty = dim_label("No disks detected");
    let storage_box = gtk::Box::new(Orientation::Vertical, 12);
    storage_box.set_hexpand(true);
    storage_inner.append(&storage_empty);
    storage_inner.append(&storage_box);
    bottom_row.append(&storage_card);

    let (sensors_card, sensors_inner) = card("Sensors");
    let sensors_empty = dim_label("No sensors detected");
    let sensor_box = gtk::FlowBox::new();
    sensor_box.set_selection_mode(gtk::SelectionMode::None);
    sensor_box.set_max_children_per_line(2);
    sensor_box.set_min_children_per_line(2);
    sensor_box.set_homogeneous(true);
    sensor_box.set_column_spacing(8);
    sensor_box.set_row_spacing(8);
    sensor_box.set_hexpand(true);
    sensors_inner.append(&sensors_empty);
    sensors_inner.append(&sensor_box);
    bottom_row.append(&sensors_card);
    overview_content.append(&bottom_row);

    let overview_clamp = adw::Clamp::new();
    overview_clamp.set_maximum_size(1050);
    overview_clamp.set_child(Some(&overview_content));
    let overview_scrolled = scrolled(&overview_clamp);
    stack.add_titled(&overview_scrolled, Some("overview"), "Overview");

    // Processes page
    let processes_content = gtk::Box::new(Orientation::Vertical, 16);
    processes_content.set_margin_top(18);
    processes_content.set_margin_bottom(26);
    processes_content.set_margin_start(18);
    processes_content.set_margin_end(18);

    let processes_group = adw::PreferencesGroup::new();
    processes_group.set_title("Top processes");
    processes_group.set_description(Some("Sorted by CPU usage • refreshed every 2 seconds"));

    let process_rows: Vec<ProcessRow> = (0..12).map(|_| make_process_row()).collect();
    for process_row in &process_rows {
        processes_group.add(&process_row.row);
    }
    processes_content.append(&processes_group);

    let processes_clamp = adw::Clamp::new();
    processes_clamp.set_maximum_size(900);
    processes_clamp.set_child(Some(&processes_content));
    let processes_scrolled = scrolled(&processes_clamp);
    stack.add_titled(&processes_scrolled, Some("processes"), "Processes");

    let storage_rows = Rc::new(RefCell::new(Vec::<DiskRow>::new()));
    let sensor_chips = Rc::new(RefCell::new(Vec::<SensorChip>::new()));

    // Initial data population
    {
        let state = monitor.borrow();
        let cpus = state.system.cpus();
        let average_frequency = if cpus.is_empty() {
            0.0
        } else {
            cpus.iter().map(|cpu| cpu.frequency() as f64).sum::<f64>() / cpus.len() as f64
        };
        cpu_cores.set_label(&format!(
            "{} cores • {} threads",
            physical_cores,
            cpus.len()
        ));
        cpu_freq.set_label(&format!("Avg {:.2} GHz", average_frequency / 1000.0));
        cpu_load.set_label(&format!(
            "Load {:.2}",
            System::load_average().map(|load| load.one).unwrap_or(0.0)
        ));
        update_processes(&process_rows, &state.system);
        sync_storage(
            &storage_box,
            &mut storage_rows.borrow_mut(),
            &storage_empty,
            &state.disks,
        );
        sync_sensors(
            &sensor_box,
            &mut sensor_chips.borrow_mut(),
            &sensors_empty,
            &state.components,
        );
    }

    let monitor_for_timer = monitor.clone();
    let storage_rows_for_timer = storage_rows.clone();
    let sensor_chips_for_timer = sensor_chips.clone();

    glib::timeout_add_local(Duration::from_secs(1), move || {
        let mut state = monitor_for_timer.borrow_mut();
        state.refresh();

        let system = &state.system;
        let cpus = system.cpus();

        // CPU
        let cpu_usage_value = f64::from(system.global_cpu_usage());
        cpu_usage.set_label(&format::percent(cpu_usage_value));
        cpu_graph.push(0, cpu_usage_value);
        for (bar, cpu) in core_bars.iter().zip(cpus.iter()) {
            bar.set_value((f64::from(cpu.usage()) / 100.0).clamp(0.0, 1.0));
        }
        let average_frequency = if cpus.is_empty() {
            0.0
        } else {
            cpus.iter().map(|cpu| cpu.frequency() as f64).sum::<f64>() / cpus.len() as f64
        };
        cpu_cores.set_label(&format!(
            "{} cores • {} threads",
            physical_cores,
            cpus.len()
        ));
        cpu_freq.set_label(&format!("Avg {:.2} GHz", average_frequency / 1000.0));
        cpu_load.set_label(&format!(
            "Load {:.2}",
            System::load_average().map(|load| load.one).unwrap_or(0.0)
        ));

        // Memory
        let total_memory = system.total_memory();
        let used_memory = system.used_memory();
        let available_memory = system.available_memory();
        let memory_fraction = if total_memory > 0 {
            used_memory as f64 / total_memory as f64
        } else {
            0.0
        };
        memory_percent.set_label(&format::percent(memory_fraction * 100.0));
        memory_bar.set_fraction(memory_fraction.clamp(0.0, 1.0));
        memory_graph.push(0, memory_fraction * 100.0);
        memory_detail.set_label(&format!(
            "Used {} • Available {}",
            format::bytes(used_memory),
            format::bytes(available_memory)
        ));

        let total_swap = system.total_swap();
        let used_swap = system.used_swap();
        let swap_fraction = if total_swap > 0 {
            used_swap as f64 / total_swap as f64
        } else {
            0.0
        };
        swap_bar.set_fraction(swap_fraction.clamp(0.0, 1.0));
        if total_swap > 0 {
            swap_detail.set_label(&format!(
                "{} / {} ({})",
                format::bytes(used_swap),
                format::bytes(total_swap),
                format::percent(swap_fraction * 100.0)
            ));
        } else {
            swap_detail.set_label("Disabled");
        }

        // GPU
        if let Some(sample) = state.gpu.sample() {
            gpu_name.set_label(&sample.name);
            gpu_usage.set_label(&format::percent(sample.utilization_gpu));
            gpu_graph.set_dimmed(false);
            gpu_graph.push(0, sample.utilization_gpu);

            let memory_fraction = if sample.memory_total > 0 {
                sample.memory_used as f64 / sample.memory_total as f64
            } else {
                0.0
            };
            gpu_memory_label.set_label(&format!(
                "{} / {} ({})",
                format::bytes(sample.memory_used),
                format::bytes(sample.memory_total),
                format::percent(memory_fraction * 100.0)
            ));
            gpu_memory_bar.set_fraction(memory_fraction.clamp(0.0, 1.0));
            gpu_temp.set_label(
                &sample
                    .temperature_c
                    .map(|value| format!("{value}°C"))
                    .unwrap_or_else(|| "—".to_string()),
            );
            gpu_power.set_label(
                &sample
                    .power_w
                    .map(|value| format!("{value:.1} W"))
                    .unwrap_or_else(|| "—".to_string()),
            );
            gpu_fan.set_label(
                &sample
                    .fan_percent
                    .map(|value| format!("{value}%"))
                    .unwrap_or_else(|| "—".to_string()),
            );
            gpu_vram_util.set_label(
                &sample
                    .utilization_memory
                    .map(|value| format!("{value}%"))
                    .unwrap_or_else(|| "—".to_string()),
            );
        } else {
            gpu_name.set_label("NVIDIA GPU not detected");
            gpu_usage.set_label("—");
            gpu_graph.set_dimmed(true);
            gpu_memory_label.set_label("NVML unavailable");
            gpu_memory_bar.set_fraction(0.0);
            gpu_temp.set_label("—");
            gpu_power.set_label("—");
            gpu_fan.set_label("—");
            gpu_vram_util.set_label("—");
        }

        // Network
        net_down_label.set_label(&format!("↓ {}", format::rate(state.net_down)));
        net_up_label.set_label(&format!("↑ {}", format::rate(state.net_up)));
        network_graph.push(0, state.net_down);
        network_graph.push(1, state.net_up);
        network_detail.set_label(&format!(
            "Total since boot  ↓ {}  ↑ {}",
            format::bytes(state.net_total_down),
            format::bytes(state.net_total_up)
        ));

        // Storage and sensors
        sync_storage(
            &storage_box,
            &mut storage_rows_for_timer.borrow_mut(),
            &storage_empty,
            &state.disks,
        );
        sync_sensors(
            &sensor_box,
            &mut sensor_chips_for_timer.borrow_mut(),
            &sensors_empty,
            &state.components,
        );

        // Uptime and processes
        uptime_value.set_label(&format::uptime(System::uptime().unwrap_or(0)));
        if state.tick.is_multiple_of(2) {
            update_processes(&process_rows, &state.system);
        }

        glib::ControlFlow::Continue
    });

    let content = gtk::Box::new(Orientation::Vertical, 0);
    content.append(&switcher_wrap);
    content.append(&stack);

    let toolbar = adw::ToolbarView::new();
    toolbar.add_top_bar(&header);
    toolbar.set_content(Some(&content));

    window.set_content(Some(&toolbar));
    window.present();
}
