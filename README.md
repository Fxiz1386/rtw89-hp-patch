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

## 🔍 El Descubrimiento Clave
El driver in-kernel `rtw89` asigna tanto la tarjeta estándar 2T2R (`0xb852`) como la tarjeta 1T1R recortada de HP (`0xb85b`) al mismo perfil con **`rf_path_num = 2` y `rx_nss = 2`**. Al escuchar por una antena física inexistente (-94 dBm), el algoritmo de modulación castiga la velocidad reduciéndola a 19.5 Mbps.
