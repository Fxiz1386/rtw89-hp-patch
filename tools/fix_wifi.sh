#!/usr/bin/env bash
set -e

# Script de rescate inmediato de Wi-Fi
# Corrige la compresión de los módulos del kernel con CRC32 y levanta la interfaz

if [ "$EUID" -ne 0 ]; then
  echo "Requiere privilegios de superusuario (sudo)."
  exec sudo bash "$0" "$@"
fi

KVER=$(uname -r)
SRC_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/../upstream/wireless-next/drivers/net/wireless/realtek/rtw89" && pwd)"
TARGET_DIR="/lib/modules/${KVER}/updates/drivers/net/wireless/realtek/rtw89"

# Si DKMS ya gestiona el driver, no instalar una copia manual en updates/:
# Fedora busca updates/ antes que extra/ (DKMS) y la copia manual quedaría
# tapando a DKMS en futuras recompilaciones.
if [ "${FORCE_MANUAL:-0}" != "1" ] && command -v dkms >/dev/null 2>&1 \
   && dkms status rtw89-hp 2>/dev/null | grep -q "${KVER}.*installed"; then
  echo "AVISO: rtw89-hp ya está instalado vía DKMS para ${KVER}."
  echo "Para reinstalar usa tools/install_dkms.sh (o FORCE_MANUAL=1 $0)."
  exit 1
fi

echo "=== Restaurando y cargando Wi-Fi (RTL8852BE 1T1R) ==="
mkdir -p "${TARGET_DIR}"
rm -f "${TARGET_DIR}"/*

MODULES=(
  "rtw89_core.ko"
  "rtw89_pci.ko"
  "rtw89_8852b_common.ko"
  "rtw89_8852b.ko"
  "rtw89_8852be.ko"
)

for mod in "${MODULES[@]}"; do
  echo "Instalando ${mod} con verificación CRC32 para el Kernel..."
  cp -f "${SRC_DIR}/${mod}" "${TARGET_DIR}/${mod}"
  xz -f --check=crc32 "${TARGET_DIR}/${mod}"
done

echo "Actualizando dependencias con depmod..."
depmod -a "${KVER}"

echo "Cargando controlador en el kernel..."
modprobe rtw89_8852be

echo ""
echo "=== ¡Wi-Fi Restaurado! ==="
ip link show wlo1
