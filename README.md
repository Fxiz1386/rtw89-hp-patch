# rtw89-hp-patch: Optimización y Soporte 1T1R para Realtek RTL8852BE en Linux

Proyecto enfocado en resolver el colapso de modulación de descarga (RX bitrate a MCS 2 / 19.5 Mbps) y las desconexiones intermitentes en portátiles HP con tarjeta **Realtek RTL8852BE-VS [1T1R]** (`10ec:b85b`, subsistema `103c:88e6`).

---

## 📁 Estructura del Workspace

```text
rtw89-hp-patch/
├── README.md               # Resumen del proyecto y guía rápida
├── ROOT_CAUSE_ANALYSIS.md  # Análisis técnico del fallo en el código del kernel
├── HARDWARE_SPECS.md       # Datos de hardware, señal y diagnóstico de tu equipo
├── ROADMAP.md              # Fases del proyecto desde análisis hasta envío upstream
├── upstream/               # Código fuente oficial clonado (lwfinger/rtw89)
│   └── rtw89/
├── patches/                # Parches .patch generados para el driver
├── tools/                  # Scripts de automatización y diagnóstico
│   ├── check_rates.sh      # Monitor en tiempo real de modulación y tasas de enlace
│   ├── build.sh            # Compilador local del módulo modificado
│   ├── extract_acpi.sh     # Extractor de tablas ACPI/DSDT
│   └── protect_networkmanager.sh # Blindaje de prioridades de red en NetworkManager
└── windows_driver/         # Carpeta para colocar el driver .inf de Windows a analizar
```

---

## 🚀 Inicio Rápido

### 1. Monitorizar el estado de tu Wi-Fi en tiempo real
Para ver la modulación, la tasa RX/TX y la señal por antena:
```bash
./tools/check_rates.sh
```

### 2. Proteger NetworkManager contra saltos a redes lejanas
Da prioridad a la red Wi-Fi **activa** (o a la que indiques) y desactiva la autoconexión de redes no deseadas:
```bash
./tools/protect_networkmanager.sh                              # red activa, prioridad 100
./tools/protect_networkmanager.sh -c "MiRed" --no-auto "RedLejana"
```

> El parche del driver, el modo Zero-Sleep y los ajustes `sysctl` son **globales** (valen en cualquier red).
> El **BSSID lock** (`optimize_latency.sh` y la GUI) se aplica a la red activa en ese momento y **se omite si la red tiene varios puntos de acceso** (centros comerciales, universidades, mesh), para no romper el roaming. `--restore` libera todas las redes bloqueadas (registradas en `/var/lib/rtw89-hp/bssid-locks`) y la activa.

### 3. Compilar el código del driver
```bash
./tools/build.sh
```

---

## 🏆 Resultados Verificados (Antes vs Después)

| Parámetro | Driver Stock (Linux Kernel) | Driver Parcheado (1T1R HP Fix) |
| :--- | :--- | :--- |
| **Antenas Detectadas** | 2 Cadenas (`-60 [-91, -60] dBm`) | **1 Cadena Físca (`-25 [-25] dBm`)** |
| **RX PHY (Modulación)** | 19.5 MBit/s (MCS 2 / 20 MHz) | **390.0 MBit/s (VHT-MCS 9 / 80 MHz)** |
| **TX PHY (Modulación)** | 260.0 MBit/s (MCS 5 / 80 MHz) | **433.3 MBit/s (VHT-MCS 9 / 80 MHz)** |
| **Velocidad Real (Speedtest)**| **~15 Mbps** (1.87 MB/s) | **300.0 Mbps** (35.66 MB/s) 🚀 |

---

## 🛠️ Herramienta en Rust (`rtw89-tool`)
Desarrollada para análisis y monitoreo de bajo consumo en `/home/fxiz/rtw89-hp-patch/tools/rtw89-tool`:
```bash
# Monitoreo en vivo de antenas, PHY y throughput
./tools/rtw89-tool/target/release/rtw89-tool monitor

# Analizar archivos INF del driver de Windows
./tools/rtw89-tool/target/release/rtw89-tool analyze-inf windows_driver/extracted/src/Drivers/RTWLANE_Driver/Win10X64/netrtwlane601.inf
```

---

## 💾 Instalación Permanente (Sobrevive a Reinicios)

### Opción A: Instalación Directa en Kernel Updates (Inmediata)
Instala los módulos compilados en `/lib/modules/$(uname -r)/updates/` para que Fedora los cargue automáticamente al encender:
```bash
sudo ./tools/install_system.sh
```
Para volver al controlador stock en cualquier momento:
```bash
sudo ./tools/uninstall_system.sh
```

### Opción B: DKMS (Recompilación automática en cada actualización de Fedora)
```bash
sudo ./tools/install_dkms.sh
```

---

## 🔍 El Descubrimiento Clave
El driver in-kernel `rtw89` asigna tanto la tarjeta estándar 2T2R (`0xb852`) como la tarjeta 1T1R recortada de HP (`0xb85b`) al mismo perfil con **`rf_path_num = 2` y `rx_nss = 2`**. Al escuchar por una antena física inexistente (-94 dBm), el algoritmo de modulación castiga la velocidad reduciéndola a 19.5 Mbps.

---

## ✅ Verificación (13-dic-2026, kernel 7.3.8-200.fc44)

- **Instalación real:** el driver activo lo gestiona **DKMS** (`rtw89-hp/1.0`, módulos en `/lib/modules/$(uname -r)/extra/`). Los originales de Fedora están guardados en `/var/lib/dkms/rtw89-hp/original_module/`. `updates/` está vacío: **no** uses `install_system.sh`/`fix_wifi.sh` junto con DKMS (ahora se niegan salvo `FORCE_MANUAL=1`), porque `updates/` tiene prioridad sobre `extra/` y la copia manual taparía las recompilaciones de DKMS.
- **El efuse de esta tarjeta reporta `RFE: 41`** (ver `dmesg`). La rama wireless-next ya activa `RTW89_QUIRK_1ANT` automáticamente para RFE 41 (`rtw8852b.c`, `rtw8852b_read_efuse`); el módulo stock de Fedora 7.3.8 todavía **no** lo hace (comprobado desensamblando el módulo original).
- **Lo que de verdad aporta el parche** sobre wireless-next:
  1. `mac.c`: fuerza `tx_nss = rx_nss = 1` con el quirk. Upstream solo fija `tx_ant/rx_ant = 1`, así que seguiría anunciando 2 flujos espaciales al router: este es el arreglo clave del colapso de MCS.
  2. `core.c`: anuncia a cfg80211 solo la antena B (`Available Antennas: TX 0x2 RX 0x2`).
  3. `rtw8852b_common.c`: el RSSI se reporta solo de la ruta B (sin la cadena fantasma de -91 dBm).
- **Cambio del parche:** el ID comodín `10ec:b85b` vuelve al perfil stock (antes forzaba 1 antena en *cualquier* RTL8852BE-VS de cualquier fabricante). La entrada específica `103c:88e6` de HP se mantiene como respaldo.
- **Bluetooth comparte la antena física (ruta B / BTG)** con el Wi-Fi: con BT activo (mandos, audífonos) el coexistence hace TDMA y sube el jitter. Para juego en la nube, mejor BT apagado o un dongle 2.4 GHz.
- Las cifras de -25 dBm / 300 Mbps son pegado al router. A media distancia (-67 dBm) lo normal con 1 antena es VHT-MCS 3-5 (≈100-200 Mbps PHY).
