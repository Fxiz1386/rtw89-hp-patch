#!/usr/bin/env bash
# Script para compilar el módulo rtw89 en upstream/rtw89

ROOT_DIR="$(cd "$(dirname "$0")/.." && pwd)"
SRC_DIR="$ROOT_DIR/upstream/wireless-next/drivers/net/wireless/realtek/rtw89"

echo "=== Compilando rtw89 en $SRC_DIR ==="
make -C /lib/modules/$(uname -r)/build M="$SRC_DIR" -j"$(nproc)" modules

if [ $? -eq 0 ]; then
    echo -e "\n[EXITO] Módulos compilados correctamente para $(uname -r)."
    echo "Archivos generados:"
    ls -lh "$SRC_DIR"/rtw89_8852be.ko "$SRC_DIR"/rtw89_pci.ko "$SRC_DIR"/rtw89_core.ko 2>/dev/null || true
    echo -e "\nPara probar el módulo compilado temporalmente:"
    echo "  $ROOT_DIR/tools/load_patched_driver.sh"
else
    echo -e "\n[ERROR] Falló la compilación. Revisa si faltan dependencias (kernel-devel)."
fi
