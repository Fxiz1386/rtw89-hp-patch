#!/usr/bin/env bash
# Carga en caliente los módulos modificados de rtw89 con soporte 1T1R

BUILD_DIR="$(cd "$(dirname "$0")/.." && pwd)/upstream/wireless-next/drivers/net/wireless/realtek/rtw89"

MODULES=(
    "rtw89_core.ko"
    "rtw89_pci.ko"
    "rtw89_8852b_common.ko"
    "rtw89_8852b.ko"
    "rtw89_8852be.ko"
)

echo "=== Comprobando módulos compilados ==="
for mod in "${MODULES[@]}"; do
    if [ ! -f "$BUILD_DIR/$mod" ]; then
        echo "Error: $BUILD_DIR/$mod no existe. Ejecuta primero la compilación."
        exit 1
    fi
done

echo "=== Descargando controladores en ejecución ==="
sudo rmmod rtw89_8852be 2>/dev/null || true
sudo rmmod rtw89_8852b 2>/dev/null || true
sudo rmmod rtw89_8852b_common 2>/dev/null || true
sudo rmmod rtw89_pci 2>/dev/null || true
sudo rmmod rtw89_core 2>/dev/null || true
sleep 1

echo "=== Insertando módulos parcheados en orden de dependencias ==="
for mod in "${MODULES[@]}"; do
    echo "Cargando $mod..."
    sudo insmod "$BUILD_DIR/$mod" || {
        echo "Error insertando $mod"
        exit 1
    }
done

echo "=== Módulos cargados con éxito. Esperando a la interfaz de red... ==="
sleep 3
ip -br link show dev wlo1 2>/dev/null || ip -br link show

echo -e "\n=== Verifica el estado en tiempo real con: ==="
echo "  /home/fxiz/rtw89-hp-patch/tools/rtw89-tool/target/release/rtw89-tool monitor"
