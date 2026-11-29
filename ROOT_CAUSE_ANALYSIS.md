# Análisis Causa Raíz: El Fallo Arquitectural en rtw89 para RTL8852BE 1T1R

## 1. El Descubrimiento en el Código Fuente
En el código fuente oficial de `rtw89` (`upstream/rtw89/rtw8852be.c`), la tabla de dispositivos PCI define:

```c
static const struct pci_device_id rtw89_8852be_id_table[] = {
	{
		PCI_DEVICE(PCI_VENDOR_ID_REALTEK, 0xb852), // 2T2R (2 antenas)
		.driver_data = (kernel_ulong_t)&rtw89_8852be_info,
	},
	{
		PCI_DEVICE(PCI_VENDOR_ID_REALTEK, 0xb85b), // 1T1R (1 sola antena)
		.driver_data = (kernel_ulong_t)&rtw89_8852be_info,
	},
	{},
};
```

Ambos dispositivos (`0xb852` de 2 antenas y `0xb85b` de 1 antena) están asignados **a la misma estructura genérica `rtw89_8852be_info`**.

## 2. Lo que define `rtw89_8852be_info`
A su vez, `rtw89_8852be_info` apunta a `rtw8852b_chip_info` (`rtw8852b.c` líneas 2624-2626):

```c
const struct rtw89_chip_info rtw8852b_chip_info = {
	...
	.rf_table = {&rtw89_8852b_phy_radioa_table,
	             &rtw89_8852b_phy_radiob_table,},
	...
	.rf_path_num = 2,
	.tx_nss      = 2,
	.rx_nss      = 2,
};
```

## 3. La Incoherencia
- El hardware físico es `0xb85b` (**1T1R**), lo que significa que el fabricante del portátil (HP) solo cableó **1 antena física**.
- El controlador de Linux le dice al kernel y al subsistema inalámbrico (`mac80211`) que el chip tiene **2 caminos de radiofrecuencia (`rf_path_num = 2`) y 2 flujos espaciales (`rx_nss = 2`)**.
- Durante la recepción (RX), el chip intenta procesar señales combinadas de la Cadena 0 (-94 dBm ruido) y la Cadena 1 (-60 dBm señal real).
- Los algoritmos de tasa (Rate Adaptation) detectan una tasa masiva de errores en la Cadena 0 y castigan inmediatamente la modulación bajándola a **VHT-MCS 2 (19.5 Mbps)**.
- Adicionalmente, el subsistema Bluetooth Coexistence (`rtw8852b_btc_set_rfe`) calcula:
  `md->md.ant.num = (md->md.rfe_type % 2 ? 2 : 3);`
  Asumiendo siempre 2 o 3 antenas, interfiriendo cuando Bluetooth intenta compartir la antena física.

## 4. La Solución Técnica
1. Crear una estructura específica `rtw8852b_1t1r_chip_info` (o aplicar un quirk dinámico para `0xb85b` / subsistema `103c:88e6`).
2. Ajustar:
   - `rf_path_num = 1`
   - `tx_nss = 1`
   - `rx_nss = 1`
   - Mapear el camino RF activo a la cadena física conectada.
