#!/usr/bin/env bash
set -e

# Desinstalador del controlador rtw89 parcheado
# Elimina los módulos de updates/ y restaura el controlador original de Fedora

KVER=$(uname -r)
TARGET_DIR="/lib/modules/${KVER}/updates/drivers/net/wireless/realtek/rtw89"

echo "=== Restaurando controlador stock de Fedora rtw89 ==="

if [ "$EUID" -ne 0 ]; then
  echo "Este script requiere privilegios de superusuario (sudo)."
  exec sudo bash "$0" "$@"
fi

if [ -d "${TARGET_DIR}" ]; then
  echo "Eliminando módulos de ${TARGET_DIR}..."
  rm -rf "${TARGET_DIR}"
fi

if command -v dkms >/dev/null 2>&1 && dkms status rtw89-hp 2>/dev/null | grep -q .; then
  echo "Eliminando rtw89-hp de DKMS (restaura los módulos originales de Fedora)..."
  dkms remove rtw89-hp/1.0 --all || true
  rm -rf /usr/src/rtw89-hp-1.0
fi

echo "Actualizando dependencias de módulos con depmod..."
depmod -a "${KVER}"

echo ""
echo "=== Controlador original restaurado ==="
echo "Verificación de depmod para rtw89_8852be:"
modinfo -F filename rtw89_8852be
