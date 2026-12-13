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

/// Conexión Wi-Fi activa según NetworkManager.
#[derive(Debug, Clone)]
pub struct ActiveWifi {
    pub connection: String,
    pub iface: String,
}

fn run_stdout(cmd: &str, args: &[&str]) -> Option<String> {
    let out = Command::new(cmd).args(args).output().ok()?;
    out.status
        .success()
        .then(|| String::from_utf8_lossy(&out.stdout).into_owned())
}

/// Devuelve la conexión Wi-Fi activa (nombre de la conexión e interfaz).
pub fn active_wifi() -> Option<ActiveWifi> {
    let out = run_stdout(
        "nmcli",
        &[
            "-t",
            "-e",
            "no",
            "-f",
            "NAME,TYPE,DEVICE",
            "con",
            "show",
            "--active",
        ],
    )?;
    out.lines().find_map(|line| {
        // El nombre puede contener ':' → separar desde la derecha.
        let mut parts = line.rsplitn(3, ':');
        let iface = parts.next()?;
        let kind = parts.next()?;
        let name = parts.next()?;
        (kind == "802-11-wireless").then(|| ActiveWifi {
            connection: name.to_string(),
            iface: iface.to_string(),
        })
    })
}

/// Interfaz Wi-Fi a usar: la activa o, si no hay conexión, la primera que reporte `iw`.
pub fn wifi_iface() -> String {
    if let Some(a) = active_wifi() {
        return a.iface;
    }
    run_stdout("iw", &["dev"])
        .and_then(|o| {
            o.lines()
                .find_map(|l| l.trim().strip_prefix("Interface ").map(str::to_string))
        })
        .unwrap_or_else(|| "wlan0".to_string())
}

/// BSSID (MAC del router) al que está asociada la interfaz.
pub fn current_bssid(iface: &str) -> Option<String> {
    run_stdout("iw", &["dev", iface, "link"])?
        .lines()
        .find_map(|l| l.strip_prefix("Connected to "))
        .and_then(|rest| rest.split_whitespace().next())
        .map(|b| b.to_uppercase())
}

/// Número de puntos de acceso distintos que emiten `ssid` (último escaneo).
pub fn ssid_ap_count(ssid: &str) -> usize {
    let Some(out) = run_stdout(
        "nmcli",
        &[
            "-t",
            "-e",
            "no",
            "-f",
            "BSSID,SSID",
            "dev",
            "wifi",
            "list",
            "--rescan",
            "no",
        ],
    ) else {
        return 0;
    };
    let mut bssids: Vec<&str> = out
        .lines()
        .filter(|l| l.len() > 18 && &l[18..] == ssid)
        .map(|l| &l[..17])
        .collect();
    bssids.sort_unstable();
    bssids.dedup();
    bssids.len()
}

/// Puerta de enlace (router) por defecto de la interfaz.
fn default_gateway(iface: &str) -> Option<String> {
    let out = run_stdout("ip", &["-4", "route", "show", "default", "dev", iface])?;
    let mut words = out.split_whitespace();
    while let Some(w) = words.next() {
        if w == "via" {
            return words.next().map(str::to_string);
        }
    }
    None
}

pub fn get_telemetry() -> Telemetry {
    const NA: &str = "—";
    let iface = wifi_iface();
    let mut telem = Telemetry {
        latency_ms: NA.to_string(),
        jitter_ms: NA.to_string(),
        signal_dbm: NA.to_string(),
        tx_rate: NA.to_string(),
        rx_rate: NA.to_string(),
        ssid: "Desconectado".to_string(),
        bssid: NA.to_string(),
        driver_status: "Driver stock".to_string(),
    };

    // 1. Latencia y jitter (mdev) hacia el router real de la red activa
    if let Some(gw) = default_gateway(&iface) {
        if let Some(out) = run_stdout(
            "ping",
            &["-n", "-q", "-c", "3", "-i", "0.2", "-W", "1", &gw],
        ) {
            // "rtt min/avg/max/mdev = 0.812/0.950/1.101/0.118 ms"
            if let Some(vals) = out
                .lines()
                .find_map(|l| l.split(" = ").nth(1).filter(|_| l.starts_with("rtt")))
            {
                let v: Vec<&str> = vals.trim_end_matches(" ms").split('/').collect();
                if v.len() == 4 {
                    telem.latency_ms = v[1].to_string();
                    telem.jitter_ms = format!("±{}", v[3]);
                }
            }
        }
    }

    // 2. Señal, tasas físicas, SSID y BSSID desde iw
    if let Some(out) = run_stdout("iw", &["dev", &iface, "link"]) {
        for line in out.lines() {
            let t = line.trim();
            if let Some(rest) = t.strip_prefix("Connected to ") {
                if let Some(b) = rest.split_whitespace().next() {
                    telem.bssid = b.to_uppercase();
                }
            } else if let Some(v) = t.strip_prefix("SSID: ") {
                telem.ssid = v.to_string();
            } else if let Some(v) = t.strip_prefix("signal: ") {
                if let Some(n) = v.split_whitespace().next() {
                    telem.signal_dbm = n.to_string();
                }
            } else if let Some(v) = t.strip_prefix("tx bitrate: ") {
                if let Some(n) = v.split_whitespace().next() {
                    telem.tx_rate = n.to_string();
                }
            } else if let Some(v) = t.strip_prefix("rx bitrate: ") {
                if let Some(n) = v.split_whitespace().next() {
                    telem.rx_rate = n.to_string();
                }
            }
        }
    }

    // 3. Estado del controlador: ¿parche 1T1R cargado? (módulo fuera del árbol → taint 'O')
    let patched = fs::read_to_string("/sys/module/rtw89_core/taint")
        .map(|t| t.contains('O'))
        .unwrap_or(false);
    let zero_sleep = fs::read_to_string("/sys/module/rtw89_core/parameters/disable_ps_mode")
        .map(|v| v.trim() == "Y")
        .unwrap_or(false);
    telem.driver_status = match (patched, zero_sleep) {
        (true, true) => "Parche 1T1R · Zero-Sleep",
        (true, false) => "Parche 1T1R Activo",
        (false, true) => "Driver stock · Zero-Sleep",
        (false, false) => "Driver stock",
    }
    .to_string();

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
    if let Some(active) = active_wifi() {
        if let Some(out) = run_stdout(
            "nmcli",
            &[
                "-g",
                "802-11-wireless.bssid",
                "con",
                "show",
                &active.connection,
            ],
        ) {
            let bssid = out.trim();
            state.bssid_lock = !bssid.is_empty() && bssid != "--";
        }
    }

    // UDP buffers
    if let Ok(output) = Command::new("sysctl")
        .args(["-n", "net.core.rmem_max"])
        .output()
    {
        let val: u64 = String::from_utf8_lossy(&output.stdout)
            .trim()
            .parse()
            .unwrap_or(0);
        state.udp_buffers = val >= 16777216;
    }

    // Busy polling
    if let Ok(output) = Command::new("sysctl")
        .args(["-n", "net.core.busy_poll"])
        .output()
    {
        let val: u64 = String::from_utf8_lossy(&output.stdout)
            .trim()
            .parse()
            .unwrap_or(0);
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

/// Ruta al script de optimización (tools/optimize_latency.sh, junto a este crate).
fn optimize_script() -> String {
    concat!(env!("CARGO_MANIFEST_DIR"), "/../optimize_latency.sh").to_string()
}

pub fn apply_full_gaming_profile() -> Result<String, String> {
    let script_path = &optimize_script();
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
    let script_path = &optimize_script();
    let status = Command::new("pkexec")
        .args([script_path, "--restore"])
        .status()
        .or_else(|_| {
            Command::new("sudo")
                .args([script_path, "--restore"])
                .status()
        })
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
            let wifi = active_wifi().ok_or("No hay ninguna conexión Wi-Fi activa")?;
            let bssid_val = if active {
                let bssid =
                    current_bssid(&wifi.iface).ok_or("No se pudo leer el BSSID del router")?;
                let ssid = get_telemetry().ssid;
                let aps = ssid_ap_count(&ssid);
                if aps > 1 {
                    return Err(format!(
                        "'{}' tiene {} puntos de acceso: el BSSID lock impediría el roaming",
                        ssid, aps
                    ));
                }
                bssid
            } else {
                String::new()
            };
            let status = Command::new("nmcli")
                .args([
                    "con",
                    "mod",
                    &wifi.connection,
                    "802-11-wireless.bssid",
                    &bssid_val,
                ])
                .status()
                .map_err(|e| format!("Error nmcli: {}", e))?;
            if status.success() {
                Ok(if active {
                    format!("BSSID lock activado: '{}' → {}", wifi.connection, bssid_val)
                } else {
                    format!("BSSID lock desactivado en '{}'", wifi.connection)
                })
            } else {
                Err("Falló modificación en NetworkManager".to_string())
            }
        }
        "busy_polling" => {
            let val = if active { "50" } else { "0" };
            let status = Command::new("pkexec")
                .args([
                    "sysctl",
                    "-w",
                    &format!("net.core.busy_poll={}", val),
                    &format!("net.core.busy_read={}", val),
                ])
                .status()
                .or_else(|_| {
                    Command::new("sudo")
                        .args([
                            "sysctl",
                            "-w",
                            &format!("net.core.busy_poll={}", val),
                            &format!("net.core.busy_read={}", val),
                        ])
                        .status()
                })
                .map_err(|e| format!("Error sysctl: {}", e))?;
            if status.success() {
                Ok(format!(
                    "Busy polling {}",
                    if active {
                        "50µs activo"
                    } else {
                        "desactivado"
                    }
                ))
            } else {
                Err("Falló configuración de sysctl".to_string())
            }
        }
        "udp_buffers" => {
            let rmem = if active { "16777216" } else { "212992" };
            let status = Command::new("pkexec")
                .args(["sysctl", "-w", &format!("net.core.rmem_max={}", rmem)])
                .status()
                .or_else(|_| {
                    Command::new("sudo")
                        .args(["sysctl", "-w", &format!("net.core.rmem_max={}", rmem)])
                        .status()
                })
                .map_err(|e| format!("Error sysctl: {}", e))?;
            if status.success() {
                Ok(format!(
                    "Buffers UDP {}",
                    if active {
                        "16MB ampliados"
                    } else {
                        "estándar"
                    }
                ))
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
