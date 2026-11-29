#!/usr/bin/env bash
# Carga en caliente los módulos modificados de rtw89 con soporte 1T1R

BUILD_DIR="$(cd "$(dirname "$0")/.." && pwd)/upstream/wireless-next/drivers/net/wireless/realtek/rtw89"

echo "=== Comprobando módulos compilados ==="
for mod in rtw89_core.ko rtw89_pci.ko rtw89_8852b_common.ko rtw89_8852be.ko; do
    if [ ! -f "$BUILD_DIR/$mod" ]; then
        echo "Error: $BUILD_DIR/$mod no existe. Ejecuta primero la compilación."
        exit 1
    fi
done

echo "=== Descargando controlador stock en ejecución ==="
sudo modprobe -r rtw89_8852be rtw89_pci rtw89_8852b_common rtw89_8852b rtw89_core 2>/dev/null || true
sleep 1

echo "=== Insertando módulos parcheados (Soporte 1T1R HP) ==="
sudo insmod "$BUILD_DIR/rtw89_core.ko"
sudo insmod "$BUILD_DIR/rtw89_pci.ko"
sudo insmod "$BUILD_DIR/rtw89_8852b_common.ko"
sudo insmod "$BUILD_DIR/rtw89_8852be.ko"

echo "=== Módulos cargados. Esperando a que NetworkManager detecte la interfaz ==="
sleep 3
ip -br link show dev wlo1 || true

echo -e "\n=== Verifica el estado en tiempo real con: ==="
echo "  /home/fxiz/rtw89-hp-patch/tools/rtw89-tool/target/release/rtw89-tool monitor"
