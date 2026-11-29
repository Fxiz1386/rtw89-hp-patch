# Hoja de Ruta del Proyecto: Parche RTL8852BE 1T1R para Linux

## Fase 1: Análisis y Extracción de Parámetros OEM
- [x] Identificar IDs de hardware (`10ec:b85b`, subsistema `103c:88e6`).
- [x] Localizar el fallo arquitectural en `rtw8852be.c` y `rtw8852b.c` (`rf_path_num=2` forzado en chip 1T1R).
- [ ] Extraer el paquete de drivers de HP para Windows (archivo `.inf`) y analizar los valores de `RfeType`, `PathA_PathB` y conmutación de antenas.
- [ ] Inspeccionar métodos `_DSM` en la tabla DSDT de la BIOS de la laptop.

## Fase 2: Prototipado del Parche en rtw89
- [ ] Definir en `rtw8852b.c` una variante de `rtw8852b_chip_info` configurada con:
  - `rf_path_num = 1`
  - `tx_nss = 1`
  - `rx_nss = 1`
  - Enmascarar la cadena de recepción a la antena física activa (Chain 1).
- [ ] Enlazar el dispositivo PCI `0xb85b` (o subsistema `103c:88e6`) a este nuevo perfil en `rtw8852be.c`.
- [ ] Compilar el módulo de prueba con `tools/build.sh`.

## Fase 3: Pruebas de Rendimiento y Estabilidad
- [ ] Cargar el módulo modificado en memoria con `insmod`.
- [ ] Ejecutar `tools/check_rates.sh` para verificar que:
  - Ya no se intente promediar la cadena fantasma (-94 dBm).
  - La modulación de recepción (RX bitrate) no colapse a MCS 2 (19 Mbps).
  - La velocidad de descarga con curl/speedtest alcance los 200+ Mbps reales.
- [ ] Monitorear estabilidad durante descargas continuas para descartar caídas de baliza (`beacon loss`).

## Fase 4: Empaquetado y Contribución Upstream
- [ ] Generar un parche Git limpio con `git format-patch`.
- [ ] Probar en modo DKMS (`dkms.conf`) para que persista automáticamente tras actualizaciones de kernel.
- [ ] Redactar el commit y enviar a la lista de correo del kernel (`linux-wireless@vger.kernel.org`) con copia al mantenedor de Realtek (`Ping-Ke Shih`).
