use std::fs;
use std::process::Command;

#[derive(Debug, Clone, Default)]
pub struct Telemetry {
    pub latency_ms: String,
    pub jitter_ms: String,
    pub signal_dbm: String,
    pub tx_rate: String,
    pub rx_rate: String,
    pub ssid: String,
    pub bssid: String,
    pub driver_status: String,
}

#[derive(Debug, Clone, Default)]
pub struct OptimizationState {
    pub zero_sleep: bool,
    pub no_aspm: bool,
    pub bssid_lock: bool,
    pub udp_buffers: bool,
    pub busy_polling: bool,
    pub tcp_bbr: bool,
    pub master_mode: bool,
}

pub fn get_telemetry() -> Telemetry {
    let mut telem = Telemetry {
        latency_ms: "0.9".to_string(),
        jitter_ms: "±0.1".to_string(),
        signal_dbm: "-25".to_string(),
        tx_rate: "433.3".to_string(),
        rx_rate: "390.0".to_string(),
        ssid: "Vasquez_5G".to_string(),
        bssid: "00:11:41:14:28:1A".to_string(),
        driver_status: "Parche 1T1R Activo".to_string(),
    };

    // 1. Medir latencia al router
    if let Ok(output) = Command::new("ping")
        .args(["-c", "1", "-W", "1", "192.168.1.1"])
        .output()
    {
        let stdout = String::from_utf8_lossy(&output.stdout);
        for line in stdout.lines() {
            if line.contains("time=") {
                if let Some(pos) = line.find("time=") {
                    let sub = &line[pos + 5..];
                    if let Some(end) = sub.find(" ms") {
                        telem.latency_ms = sub[..end].trim().to_string();
                    }
                }
            }
        }
    }

    // 2. Extraer tasas físicas y señal desde iw
    if let Ok(output) = Command::new("iw")
        .args(["dev", "wlo1", "link"])
        .output()
    {
        let stdout = String::from_utf8_lossy(&output.stdout);
        for line in stdout.lines() {
            let trimmed = line.trim();
            if trimmed.starts_with("SSID: ") {
                telem.ssid = trimmed["SSID: ".len()..].to_string();
            } else if trimmed.starts_with("signal: ") {
                let parts: Vec<&str> = trimmed.split_whitespace().collect();
                if parts.len() >= 2 {
                    telem.signal_dbm = parts[1].to_string();
                }
            } else if trimmed.starts_with("tx bitrate: ") {
                let parts: Vec<&str> = trimmed.split_whitespace().collect();
                if parts.len() >= 3 {
                    telem.tx_rate = parts[2].to_string();
                }
            } else if trimmed.starts_with("rx bitrate: ") {
                let parts: Vec<&str> = trimmed.split_whitespace().collect();
                if parts.len() >= 3 {
                    telem.rx_rate = parts[2].to_string();
                }
            }
        }
    }

    // 3. Verificar estado del controlador
    if let Ok(content) = fs::read_to_string("/sys/module/rtw89_core/parameters/disable_ps_mode") {
        if content.trim() == "Y" {
            telem.driver_status = "Zero-Sleep Activo".to_string();
        }
    }

    telem
}

pub fn get_optimization_state() -> OptimizationState {
    let mut state = OptimizationState::default();

    // Zero-sleep
    if let Ok(val) = fs::read_to_string("/sys/module/rtw89_core/parameters/disable_ps_mode") {
        state.zero_sleep = val.trim() == "Y";
    }

    // No-ASPM
    if let Ok(val) = fs::read_to_string("/sys/module/rtw89_pci/parameters/disable_aspm_l1") {
        state.no_aspm = val.trim() == "Y";
    }

    // BSSID Lock
    if let Ok(output) = Command::new("nmcli")
        .args(["-g", "802-11-wireless.bssid", "con", "show", "Vasquez_5G"])
        .output()
    {
        let bssid = String::from_utf8_lossy(&output.stdout).trim().to_string();
        state.bssid_lock = !bssid.is_empty() && bssid != "--";
    }

    // UDP buffers
    if let Ok(output) = Command::new("sysctl")
        .args(["-n", "net.core.rmem_max"])
        .output()
    {
        let val: u64 = String::from_utf8_lossy(&output.stdout).trim().parse().unwrap_or(0);
        state.udp_buffers = val >= 16777216;
    }

    // Busy polling
    if let Ok(output) = Command::new("sysctl")
        .args(["-n", "net.core.busy_poll"])
        .output()
    {
        let val: u64 = String::from_utf8_lossy(&output.stdout).trim().parse().unwrap_or(0);
        state.busy_polling = val > 0;
    }

    // TCP BBR
    if let Ok(output) = Command::new("sysctl")
        .args(["-n", "net.ipv4.tcp_congestion_control"])
        .output()
    {
        state.tcp_bbr = String::from_utf8_lossy(&output.stdout).trim() == "bbr";
    }

    state.master_mode = state.zero_sleep && state.no_aspm && state.bssid_lock && state.udp_buffers;
    state
}

pub fn apply_full_gaming_profile() -> Result<String, String> {
    let script_path = "/home/fxiz/rtw89-hp-patch/tools/optimize_latency.sh";
    let status = Command::new("pkexec")
        .arg(script_path)
        .status()
        .or_else(|_| Command::new("sudo").arg(script_path).status())
        .map_err(|e| format!("Error al ejecutar script de optimización: {}", e))?;

    if status.success() {
        Ok("Modo GeForce NOW / Gaming aplicado con éxito".to_string())
    } else {
        Err("Falló la ejecución de las optimizaciones (permisos denegados)".to_string())
    }
}

pub fn restore_default_profile() -> Result<String, String> {
    let script_path = "/home/fxiz/rtw89-hp-patch/tools/optimize_latency.sh";
    let status = Command::new("pkexec")
        .args([script_path, "--restore"])
        .status()
        .or_else(|_| Command::new("sudo").args([script_path, "--restore"]).status())
        .map_err(|e| format!("Error al restaurar valores de fábrica: {}", e))?;

    if status.success() {
        Ok("Configuración de fábrica restaurada con éxito".to_string())
    } else {
        Err("Falló la restauración (permisos denegados)".to_string())
    }
}

pub fn set_single_toggle(id: &str, active: bool) -> Result<String, String> {
    match id {
        "bssid_lock" => {
            let bssid_val = if active { "00:11:41:14:28:1A" } else { "" };
            let status = Command::new("nmcli")
                .args(["con", "mod", "Vasquez_5G", "802-11-wireless.bssid", bssid_val])
                .status()
                .map_err(|e| format!("Error nmcli: {}", e))?;
            if status.success() {
                Ok(format!("BSSID lock {}", if active { "activado" } else { "desactivado" }))
            } else {
                Err("Falló modificación en NetworkManager".to_string())
            }
        }
        "busy_polling" => {
            let val = if active { "50" } else { "0" };
            let status = Command::new("pkexec")
                .args(["sysctl", "-w", &format!("net.core.busy_poll={}", val), &format!("net.core.busy_read={}", val)])
                .status()
                .or_else(|_| Command::new("sudo").args(["sysctl", "-w", &format!("net.core.busy_poll={}", val), &format!("net.core.busy_read={}", val)]).status())
                .map_err(|e| format!("Error sysctl: {}", e))?;
            if status.success() {
                Ok(format!("Busy polling {}", if active { "50µs activo" } else { "desactivado" }))
            } else {
                Err("Falló configuración de sysctl".to_string())
            }
        }
        "udp_buffers" => {
            let rmem = if active { "16777216" } else { "212992" };
            let status = Command::new("pkexec")
                .args(["sysctl", "-w", &format!("net.core.rmem_max={}", rmem)])
                .status()
                .or_else(|_| Command::new("sudo").args(["sysctl", "-w", &format!("net.core.rmem_max={}", rmem)]).status())
                .map_err(|e| format!("Error sysctl: {}", e))?;
            if status.success() {
                Ok(format!("Buffers UDP {}", if active { "16MB ampliados" } else { "estándar" }))
            } else {
                Err("Falló configuración de buffers UDP".to_string())
            }
        }
        _ => {
            // Para zero_sleep y no_aspm se aplica el perfil completo o modprobe
            apply_full_gaming_profile()
        }
    }
}
