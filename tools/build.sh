#!/usr/bin/env bash
# Script para compilar el módulo rtw89 en upstream/rtw89

ROOT_DIR="$(cd "$(dirname "$0")/.." && pwd)"
SRC_DIR="$ROOT_DIR/upstream/rtw89"

echo "=== Compilando rtw89 en $SRC_DIR ==="
cd "$SRC_DIR" || exit 1
make clean
make -j"$(nproc)"

if [ $? -eq 0 ]; then
    echo -e "\n[EXITO] Módulo compilado correctamente."
    echo "Archivos generados:"
    ls -lh rtw89_8852be.ko rtw89_pci.ko rtw89_core.ko 2>/dev/null || true
    echo -e "\nPara probar el módulo compilado temporalmente:"
    echo "  sudo modprobe -r rtw89_8852be rtw89_pci rtw89_core"
    echo "  sudo insmod $SRC_DIR/rtw89_core.ko"
    echo "  sudo insmod $SRC_DIR/rtw89_pci.ko"
    echo "  sudo insmod $SRC_DIR/rtw89_8852be.ko"
else
    echo -e "\n[ERROR] Falló la compilación. Revisa si faltan dependencias (kernel-devel)."
fi
