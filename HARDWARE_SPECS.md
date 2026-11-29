# Especificaciones del Hardware y Diagnóstico de Red

## 1. Dispositivo PCI
- **Controlador:** Realtek Semiconductor Co., Ltd. RTL8852BE PCIe 802.11ax Wireless Network Controller [1T1R]
- **Vendor ID:** `10ec` (Realtek)
- **Device ID:** `b85b` (Variante 1T1R / RTL8852BE-VS)
- **Subsystem Vendor:** `103c` (Hewlett-Packard Company)
- **Subsystem Device:** `88e6`
- **Driver actual en uso:** `rtw89_8852be` / `rtw89_pci` / `rtw89_core`
- **Kernel Linux:** `7.3.4-200.fc44.x86_64` (Fedora 44)

## 2. Lectura de Señal y Cadenas de Antena (Diagnóstico Real)
```text
Station 00:11:41:14:28:1a (on wlo1)
	signal:     -60 [-91, -60] dBm
	signal avg: -60 [-91, -60] dBm
	tx bitrate: 260.0 MBit/s VHT-MCS 5 80MHz short GI VHT-NSS 1
	rx bitrate: 19.5 MBit/s VHT-MCS 2 VHT-NSS 1
```

- **Cadena 0 (Chain 0 / Path A):** `-91 dBm a -94 dBm` (Sin antena física conectada en placa HP).
- **Cadena 1 (Chain 1 / Path B o AUX):** `-60 dBm` (Antena física conectada).
- **Problema de Modulación:** Al promediar la cadena fantasma de -94 dBm en el algoritmo de recepción 2x2, la relación señal/ruido (SNR) se desploma, obligando a degradar la modulación a **MCS 2 (19.5 Mbps)** y provocando caídas de baliza (`beacon timeout` -> `ssid-not-found`).
