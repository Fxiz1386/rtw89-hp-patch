use std::env;
use std::fs::File;
use std::io::{self, BufRead, BufReader, Read};
use std::path::Path;
use std::process::Command;
use std::thread;
use std::time::Duration;

fn main() {
    let args: Vec<String> = env::args().collect();
    let command = args.get(1).map(|s| s.as_str()).unwrap_or("monitor");

    match command {
        "monitor" => {
            let iface = args.get(2).map(|s| s.as_str()).unwrap_or("wlo1");
            run_monitor(iface);
        }
        "analyze-inf" => {
            let default_path = "/home/fxiz/rtw89-hp-patch/windows_driver/extracted/src/Drivers/RTWLANE_Driver/Win10X64/netrtwlane601.inf";
            let path = args.get(2).map(|s| s.as_str()).unwrap_or(default_path);
            analyze_inf(path);
        }
        "check-hw" => {
            check_hardware();
        }
        _ => {
            eprintln!("Uso: rtw89-tool [monitor <interfaz> | analyze-inf <archivo.inf> | check-hw]");
        }
    }
}

fn check_hardware() {
    println!("\x1b[1;36m=== INFORMACIÓN DE HARDWARE Y CONTROLADOR (RTW89) ===\x1b[0m");

    let pci_output = Command::new("lspci")
        .args(["-nnk"])
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).to_string())
        .unwrap_or_default();

    for line in pci_output.lines() {
        if line.contains("Network controller") || line.contains("rtw89") || line.contains("Realtek") {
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
    println!("Archivo objetivo: {}\n", path);

    let mut file = match File::open(path) {
        Ok(f) => f,
        Err(e) => {
            eprintln!("Error abriendo archivo {}: {}", path, e);
            return;
        }
    };

    let mut buffer = Vec::new();
    if file.read_to_end(&mut buffer).is_err() {
        eprintln!("Error leyendo archivo");
        return;
    }

    // Windows INF files are typically UTF-16LE
    let content: String = if buffer.len() >= 2 && buffer[0] == 0xFF && buffer[1] == 0xFE {
        let u16_slice: Vec<u16> = buffer[2..]
            .chunks_exact(2)
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .collect();
        String::from_utf16_lossy(&u16_slice)
    } else {
        String::from_utf8_lossy(&buffer).to_string()
    };

    println!("\x1b[1;32m[✓] Archivo decodificado correctamente.\x1b[0m");
    println!("\x1b[1;33mBuscando dispositivo PCI HP 1T1R (B85B / 88E6)...\x1b[0m");

    for line in content.lines() {
        if line.contains("88E6103C") || line.contains("HP8852be-VS") {
            println!("  -> Coincidencia de Hardware: \x1b[1;32m{}\x1b[0m", line.trim());
        }
    }

    println!("\n\x1b[1;33mParámetros clave configurados por HP en Windows:\x1b[0m");
    let key_sections = [
        "HP.Common.reg",
        "APCI_HP_BIOS_SAR.reg",
        "RSSI2GridMode_3.reg",
        "PreferBand5G.reg",
        "G6BFCap_Enable_SU_BFee.reg",
        "AntDivEnable.reg",
        "AntDivDisable.reg",
    ];

    for sec in &key_sections {
        println!("\n\x1b[1;35mSección [{}]:\x1b[0m", sec);
        let mut in_sec = false;
        for line in content.lines() {
            let trimmed = line.trim();
            if trimmed.eq_ignore_ascii_case(&format!("[{}]", sec)) {
                in_sec = true;
                continue;
            }
            if in_sec {
                if trimmed.starts_with('[') && trimmed.ends_with(']') {
                    break;
                }
                if !trimmed.is_empty() {
                    println!("    {}", trimmed);
                }
            }
        }
    }
}

fn get_rx_tx_bytes(iface: &str) -> (u64, u64) {
    if let Ok(file) = File::open("/proc/net/dev") {
        let reader = BufReader::new(file);
        for line in reader.lines().flatten() {
            if line.contains(iface) {
                let parts: Vec<&str> = line.split_whitespace().collect();
                if parts.len() >= 10 {
                    let rx_idx = if parts[0].ends_with(':') { 1 } else { 2 };
                    let tx_idx = if parts[0].ends_with(':') { 9 } else { 10 };
                    let rx = parts.get(rx_idx).and_then(|v| v.parse().ok()).unwrap_or(0);
                    let tx = parts.get(tx_idx).and_then(|v| v.parse().ok()).unwrap_or(0);
                    return (rx, tx);
                }
            }
        }
    }
    (0, 0)
}

fn run_monitor(iface: &str) {
    println!("\x1b[2J\x1b[HIniciando monitor rtw89 en interfaz {}...", iface);

    let (mut prev_rx, mut prev_tx) = get_rx_tx_bytes(iface);
    let interval = Duration::from_secs(1);

    loop {
        thread::sleep(interval);
        let (cur_rx, cur_tx) = get_rx_tx_bytes(iface);
        let rx_rate_kb = (cur_rx.saturating_sub(prev_rx) as f64) / 1024.0;
        let tx_rate_kb = (cur_tx.saturating_sub(prev_tx) as f64) / 1024.0;
        prev_rx = cur_rx;
        prev_tx = cur_tx;

        let station_dump = Command::new("iw")
            .args(["dev", iface, "station", "dump"])
            .output()
            .map(|o| String::from_utf8_lossy(&o.stdout).to_string())
            .unwrap_or_default();

        let link_info = Command::new("iw")
            .args(["dev", iface, "link"])
            .output()
            .map(|o| String::from_utf8_lossy(&o.stdout).to_string())
            .unwrap_or_default();

        let mut ssid = "Desconectado".to_string();
        let mut freq = "".to_string();
        for line in link_info.lines() {
            let l = line.trim();
            if l.starts_with("SSID:") {
                ssid = l.replace("SSID:", "").trim().to_string();
            } else if l.starts_with("freq:") {
                freq = l.replace("freq:", "").trim().to_string();
            }
        }

        let mut signal_str = String::new();
        let mut rx_bitrate = String::new();
        let mut tx_bitrate = String::new();
        let mut rx_drops = String::new();

        for line in station_dump.lines() {
            let l = line.trim();
            if l.starts_with("signal:") && signal_str.is_empty() {
                signal_str = l.replace("signal:", "").trim().to_string();
            } else if l.starts_with("rx bitrate:") {
                rx_bitrate = l.replace("rx bitrate:", "").trim().to_string();
            } else if l.starts_with("tx bitrate:") {
                tx_bitrate = l.replace("tx bitrate:", "").trim().to_string();
            } else if l.starts_with("rx drop misc:") {
                rx_drops = l.replace("rx drop misc:", "").trim().to_string();
            }
        }

        // Limpiar pantalla y mostrar dashboard
        print!("\x1b[2J\x1b[H");
        println!("\x1b[1;36m===============================================================\x1b[0m");
        println!("\x1b[1;37m   MONITOR RTW89 (RTL8852BE 1T1R) - HP LAPTOP 15-fc0xxx\x1b[0m");
        println!("\x1b[1;36m===============================================================\x1b[0m");
        println!("  Interfaz:        \x1b[1;32m{}\x1b[0m", iface);
        println!("  Red Conectada:   \x1b[1;32m{}\x1b[0m ({} MHz)", ssid, freq);

        if !signal_str.is_empty() {
            println!("\n\x1b[1;33m[Señal de Antenas]\x1b[0m");
            println!("  Total / Cadenas: \x1b[1;37m{}\x1b[0m", signal_str);
            if signal_str.contains("[-9") {
                println!("  \x1b[1;31m⚠️ ALERTA:\x1b[0m Cadena 0 detectada en ~-94 dBm (Antena fantasma/inactiva).");
            }
        }

        println!("\n\x1b[1;33m[Modulación y Tasas Físicas (PHY)]\x1b[0m");
        println!("  TX (Subida):     \x1b[1;32m{}\x1b[0m", if tx_bitrate.is_empty() { "N/A" } else { &tx_bitrate });
        
        let rx_color = if rx_bitrate.contains("MCS 2") || rx_bitrate.contains("19.5") {
            "\x1b[1;31m" // Rojo si colapsó a MCS 2
        } else {
            "\x1b[1;32m"
        };
        println!("  RX (Descarga):   {}{}\x1b[0m", rx_color, if rx_bitrate.is_empty() { "N/A" } else { &rx_bitrate });
        if rx_bitrate.contains("MCS 2") || rx_bitrate.contains("19.5") {
            println!("  \x1b[1;31m⚠️ CUELLO DE BOTELLA:\x1b[0m La recepción está castigada a MCS 2 (19.5 Mbps) por fallo de antena.");
        }

        if !rx_drops.is_empty() {
            println!("  Paquetes RX drop: {}", rx_drops);
        }

        println!("\n\x1b[1;33m[Tráfico Real en Vivo]\x1b[0m");
        println!("  Descarga (RX):   \x1b[1;37m{:.2} KB/s\x1b[0m ({:.2} Mbps)", rx_rate_kb, rx_rate_kb * 8.0 / 1024.0);
        println!("  Subida (TX):     \x1b[1;37m{:.2} KB/s\x1b[0m ({:.2} Mbps)", tx_rate_kb, tx_rate_kb * 8.0 / 1024.0);

        println!("\n\x1b[90mPresiona Ctrl+C para salir.\x1b[0m");
    }
}
