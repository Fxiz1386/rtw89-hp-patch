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
Para evitar que se desconecte de tu red y salte a redes con señal débil:
```bash
./tools/protect_networkmanager.sh
```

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
