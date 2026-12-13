mod optimizer;

slint::include_modules!();

use std::env;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::process::Command;
use std::thread;
use std::time::Duration;

fn main() {
    let args: Vec<String> = env::args().collect();
    let command = args.get(1).map(|s| s.as_str()).unwrap_or("gui");

    match command {
        "gui" | "app" => {
            if let Err(e) = run_gui() {
                eprintln!("Error al iniciar la interfaz gráfica Slint: {}", e);
                eprintln!("Iniciando modo monitor en terminal...");
                run_monitor(&optimizer::wifi_iface());
            }
        }
        "monitor" => {
            let iface = args.get(2).cloned().unwrap_or_else(optimizer::wifi_iface);
            run_monitor(&iface);
        }
        "analyze-inf" => {
            let default_path = concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../windows_driver/extracted/src/Drivers/RTWLANE_Driver/Win10X64/netrtwlane601.inf"
            );
            let path = args.get(2).map(|s| s.as_str()).unwrap_or(default_path);
            analyze_inf(path);
        }
        "status" => {
            print_status();
        }
        "check-hw" => {
            check_hardware();
        }
        _ => {
            eprintln!(
                "Uso: rtw89-tool [gui | status | monitor <interfaz> | analyze-inf <archivo.inf> | check-hw]"
            );
        }
    }
}

/// Vuelca la telemetría en la UI.
fn push_telemetry(app_data: &AppData, telem: optimizer::Telemetry) {
    app_data.set_latency_ms(telem.latency_ms.into());
    app_data.set_jitter_ms(telem.jitter_ms.into());
    app_data.set_signal_dbm(telem.signal_dbm.into());
    app_data.set_tx_rate(telem.tx_rate.into());
    app_data.set_rx_rate(telem.rx_rate.into());
    app_data.set_ssid(telem.ssid.into());
    app_data.set_bssid(telem.bssid.into());
    app_data.set_driver_status(telem.driver_status.into());
}

/// Relee el estado real del sistema y actualiza los interruptores.
fn push_state(app_data: &AppData) {
    let state = optimizer::get_optimization_state();
    app_data.set_master_gaming_mode(state.master_mode);
    app_data.set_opt_zero_sleep(state.zero_sleep);
    app_data.set_opt_no_aspm(state.no_aspm);
    app_data.set_opt_bssid_lock(state.bssid_lock);
    app_data.set_opt_udp_buffers(state.udp_buffers);
    app_data.set_opt_busy_polling(state.busy_polling);
    app_data.set_opt_tcp_bbr(state.tcp_bbr);
}

fn run_gui() -> Result<(), slint::PlatformError> {
    let ui = MainWindow::new()?;
    let app_data = ui.global::<AppData>();
    let logic = ui.global::<Logic>();

    // Estado inicial
    let telem = optimizer::get_telemetry();
    app_data.set_log_line_2(
        match optimizer::active_wifi() {
            Some(w) => format!(
                "[OK] Conectado a '{}' ({}) vía {}.",
                telem.ssid, telem.bssid, w.iface
            ),
            None => "[WARN] No hay ninguna conexión Wi-Fi activa.".to_string(),
        }
        .into(),
    );
    push_telemetry(&app_data, telem);
    push_state(&app_data);

    // Callbacks
    let ui_handle = ui.as_weak();
    logic.on_apply_clicked(move || {
        let res = optimizer::apply_full_gaming_profile();
        if let Some(ui) = ui_handle.upgrade() {
            let app_data = ui.global::<AppData>();
            match res {
                Ok(msg) => {
                    app_data.set_log_line_3(format!("[APLICADO] {}", msg).into());
                    app_data
                        .set_status_banner("✓ Configuración de Gaming aplicada con éxito".into());
                    push_state(&app_data);
                }
                Err(err) => {
                    app_data.set_log_line_3(format!("[ERROR] {}", err).into());
                    app_data.set_status_banner("⚠ Error al aplicar cambios".into());
                }
            }
        }
    });

    let ui_handle = ui.as_weak();
    logic.on_reset_clicked(move || {
        let res = optimizer::restore_default_profile();
        if let Some(ui) = ui_handle.upgrade() {
            let app_data = ui.global::<AppData>();
            match res {
                Ok(msg) => {
                    app_data.set_log_line_3(format!("[RESTAURADO] {}", msg).into());
                    app_data.set_status_banner("Configuración de fábrica restaurada".into());
                    push_state(&app_data);
                }
                Err(err) => {
                    app_data.set_log_line_3(format!("[ERROR] {}", err).into());
                }
            }
        }
    });

    let ui_handle = ui.as_weak();
    logic.on_master_toggled(move |val| {
        if let Some(ui) = ui_handle.upgrade() {
            let app_data = ui.global::<AppData>();
            if val {
                let _ = optimizer::apply_full_gaming_profile();
                app_data.set_log_line_3("[INFO] Perfil Maestro GeForce NOW activado.".into());
                push_state(&app_data);
            } else {
                let _ = optimizer::restore_default_profile();
                app_data
                    .set_log_line_3("[INFO] Perfil Maestro desactivado (modo estándar).".into());
                push_state(&app_data);
            }
        }
    });

    let ui_handle = ui.as_weak();
    logic.on_toggle_changed(move |id, val| {
        let id_str = id.to_string();
        let res = optimizer::set_single_toggle(&id_str, val);
        if let Some(ui) = ui_handle.upgrade() {
            let app_data = ui.global::<AppData>();
            match res {
                Ok(msg) => {
                    app_data.set_log_line_3(format!("[TOGGLE] {}", msg).into());
                }
                Err(err) => {
                    app_data.set_log_line_3(format!("[ERROR] {}", err).into());
                }
            }
            push_state(&app_data);
        }
    });

    // Timer de actualización de telemetría (cada 2 segundos)
    let ui_handle = ui.as_weak();
    let timer = slint::Timer::default();
    timer.start(
        slint::TimerMode::Repeated,
        Duration::from_millis(2000),
        move || {
            if let Some(ui) = ui_handle.upgrade() {
                let telem = optimizer::get_telemetry();
                push_telemetry(&ui.global::<AppData>(), telem);
            }
        },
    );

    ui.run()
}

fn print_status() {
    let t = optimizer::get_telemetry();
    let s = optimizer::get_optimization_state();
    let conn = optimizer::active_wifi();
    let on = |b: bool| if b { "sí" } else { "no" };
    println!(
        "Conexión NM:   {}",
        conn.as_ref().map_or("—", |c| c.connection.as_str())
    );
    println!("Interfaz:      {}", optimizer::wifi_iface());
    println!("SSID / BSSID:  {} / {}", t.ssid, t.bssid);
    println!("APs con SSID:  {}", optimizer::ssid_ap_count(&t.ssid));
    println!("Señal:         {} dBm", t.signal_dbm);
    println!("TX / RX PHY:   {} / {} Mbit/s", t.tx_rate, t.rx_rate);
    println!(
        "Latencia:      {} ms ({} ms jitter)",
        t.latency_ms, t.jitter_ms
    );
    println!("Driver:        {}", t.driver_status);
    println!(
        "Optimizaciones: zero-sleep={} no-aspm={} bssid-lock={} udp={} busy-poll={} bbr={}",
        on(s.zero_sleep),
        on(s.no_aspm),
        on(s.bssid_lock),
        on(s.udp_buffers),
        on(s.busy_polling),
        on(s.tcp_bbr)
    );
}

fn check_hardware() {
    println!("\x1b[1;36m=== INFORMACIÓN DE HARDWARE Y CONTROLADOR (RTW89) ===\x1b[0m");

    let pci_output = Command::new("lspci")
        .args(["-nnk"])
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).to_string())
        .unwrap_or_default();

    for line in pci_output.lines() {
        if line.contains("Network controller") || line.contains("rtw89") || line.contains("Realtek")
        {
            println!("  {}", line);
        }
    }

    println!("\n\x1b[1;33mParámetros de kernel cargados:\x1b[0m");
    for param in &["disable_clkreq", "disable_aspm_l1", "disable_aspm_l1ss"] {
        let path = format!("/sys/module/rtw89_pci/parameters/{}", param);
        if let Ok(val) = std::fs::read_to_string(&path) {
            println!("  rtw89_pci.{} = {}", param, val.trim());
        }
    }
    if let Ok(val) = std::fs::read_to_string("/sys/module/rtw89_core/parameters/disable_ps_mode") {
        println!("  rtw89_core.disable_ps_mode = {}", val.trim());
    }
}

fn analyze_inf(path: &str) {
    println!("\x1b[1;36m=== ANÁLISIS DE DRIVER WINDOWS HP (netrtwlane601.inf) ===\x1b[0m");
    let file = match File::open(path) {
        Ok(f) => f,
        Err(e) => {
            eprintln!("No se pudo abrir el archivo INF {}: {}", path, e);
            return;
        }
    };

    let reader = BufReader::new(file);
    let mut hp_found = false;

    for (idx, line) in reader.lines().enumerate() {
        if let Ok(l) = line {
            if l.contains("8852")
                && (l.contains("103c")
                    || l.contains("103C")
                    || l.contains("88E6")
                    || l.contains("88e6"))
            {
                println!("  Línea {:>4}: {}", idx + 1, l.trim());
                hp_found = true;
            }
            if l.to_lowercase().contains("1t1r")
                || l.to_lowercase().contains("ant_type")
                || l.to_lowercase().contains("rf_path")
            {
                println!("  [PARAM] Línea {:>4}: {}", idx + 1, l.trim());
            }
        }
    }

    if hp_found {
        println!("\n\x1b[1;32m✓ Identificador OEM de HP confirmado en el INF.\x1b[0m");
    }
}

fn run_monitor(iface: &str) {
    println!("\x1b[2J\x1b[H"); // Limpiar pantalla
    let mut prev_rx_bytes: u64 = 0;
    let mut prev_tx_bytes: u64 = 0;

    loop {
        let (rx_bytes, tx_bytes) = get_interface_bytes(iface);
        let rx_rate = if prev_rx_bytes > 0 && rx_bytes >= prev_rx_bytes {
            (rx_bytes - prev_rx_bytes) as f64 / 1024.0
        } else {
            0.0
        };
        let tx_rate = if prev_tx_bytes > 0 && tx_bytes >= prev_tx_bytes {
            (tx_bytes - prev_tx_bytes) as f64 / 1024.0
        } else {
            0.0
        };

        prev_rx_bytes = rx_bytes;
        prev_tx_bytes = tx_bytes;

        let link_info = get_iw_link(iface);

        print!("\x1b[H");
        println!("===============================================================");
        println!("   MONITOR RTW89 (RTL8852BE 1T1R) - HP LAPTOP 15-fc0xxx        ");
        println!("===============================================================");
        println!("  Interfaz:        {}", iface);
        println!("  Red Conectada:   {}", link_info.ssid);
        println!();
        println!("[Señal de Antenas]");
        println!("  Total / Cadenas: {}", link_info.signal);
        println!();
        println!("[Modulación y Tasas Físicas (PHY)]");
        println!("  TX (Subida):     {}", link_info.tx_bitrate);
        println!("  RX (Descarga):   {}", link_info.rx_bitrate);
        println!("  Paquetes RX drop: {}", link_info.rx_drop);
        println!();
        println!("[Tráfico Real en Vivo]");
        println!(
            "  Descarga (RX):   {:>8.2} KB/s ({:.2} Mbps)",
            rx_rate,
            (rx_rate * 8.0) / 1024.0
        );
        println!(
            "  Subida (TX):     {:>8.2} KB/s ({:.2} Mbps)",
            tx_rate,
            (tx_rate * 8.0) / 1024.0
        );
        println!();
        println!("  Presiona Ctrl+C para salir.");
        println!("===============================================================");

        thread::sleep(Duration::from_secs(1));
    }
}

#[derive(Default)]
struct IwLinkInfo {
    ssid: String,
    signal: String,
    tx_bitrate: String,
    rx_bitrate: String,
    rx_drop: String,
}

fn get_iw_link(iface: &str) -> IwLinkInfo {
    let mut info = IwLinkInfo {
        ssid: "Desconectado".to_string(),
        signal: "N/A".to_string(),
        tx_bitrate: "N/A".to_string(),
        rx_bitrate: "N/A".to_string(),
        rx_drop: "0".to_string(),
    };

    if let Ok(output) = Command::new("iw").args(["dev", iface, "link"]).output() {
        let stdout = String::from_utf8_lossy(&output.stdout);
        for line in stdout.lines() {
            let trimmed = line.trim();
            if trimmed.starts_with("SSID: ") {
                info.ssid = trimmed["SSID: ".len()..].to_string();
            } else if trimmed.starts_with("freq: ") {
                info.ssid = format!("{} ({} MHz)", info.ssid, &trimmed["freq: ".len()..]);
            } else if trimmed.starts_with("tx bitrate: ") {
                info.tx_bitrate = trimmed["tx bitrate: ".len()..].to_string();
            } else if trimmed.starts_with("rx bitrate: ") {
                info.rx_bitrate = trimmed["rx bitrate: ".len()..].to_string();
            }
        }
    }

    if let Ok(output) = Command::new("iw")
        .args(["dev", iface, "station", "dump"])
        .output()
    {
        let stdout = String::from_utf8_lossy(&output.stdout);
        for line in stdout.lines() {
            let trimmed = line.trim();
            if trimmed.starts_with("signal: ") {
                info.signal = trimmed["signal: ".len()..].to_string();
            } else if trimmed.starts_with("rx drop misc: ") {
                info.rx_drop = trimmed["rx drop misc: ".len()..].to_string();
            }
        }
    }

    info
}

fn get_interface_bytes(iface: &str) -> (u64, u64) {
    let rx_path = format!("/sys/class/net/{}/statistics/rx_bytes", iface);
    let tx_path = format!("/sys/class/net/{}/statistics/tx_bytes", iface);

    let rx = std::fs::read_to_string(&rx_path)
        .ok()
        .and_then(|s| s.trim().parse::<u64>().ok())
        .unwrap_or(0);
    let tx = std::fs::read_to_string(&tx_path)
        .ok()
        .and_then(|s| s.trim().parse::<u64>().ok())
        .unwrap_or(0);

    (rx, tx)
}
