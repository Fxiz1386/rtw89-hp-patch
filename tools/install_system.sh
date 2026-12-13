#!/usr/bin/env bash
set -e

# Instalador del controlador rtw89 parcheado en el sistema
# Coloca los módulos en el directorio de actualizaciones prioritarias del kernel:
# /lib/modules/$(uname -r)/updates/drivers/net/wireless/realtek/rtw89/
# Esto asegura que al reiniciar el equipo, Fedora cargue automáticamente el parche.

KVER=$(uname -r)
SRC_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/../upstream/wireless-next/drivers/net/wireless/realtek/rtw89" && pwd)"
TARGET_DIR="/lib/modules/${KVER}/updates/drivers/net/wireless/realtek/rtw89"

echo "=== Instalando controlador parcheado rtw89 para kernel ${KVER} ==="

if [ "$EUID" -ne 0 ]; then
  echo "Este script requiere privilegios de superusuario (sudo)."
  exec sudo bash "$0" "$@"
fi

# Si DKMS ya gestiona el driver, no instalar una copia manual en updates/:
# Fedora busca updates/ antes que extra/ (DKMS) y la copia manual quedaría
# tapando a DKMS en futuras recompilaciones.
if [ "${FORCE_MANUAL:-0}" != "1" ] && command -v dkms >/dev/null 2>&1 \
   && dkms status rtw89-hp 2>/dev/null | grep -q "${KVER}.*installed"; then
  echo "AVISO: rtw89-hp ya está instalado vía DKMS para ${KVER}."
  echo "Para reinstalar usa tools/install_dkms.sh (o FORCE_MANUAL=1 $0)."
  exit 1
fi

MODULES=(
  "rtw89_core.ko"
  "rtw89_pci.ko"
  "rtw89_8852b_common.ko"
  "rtw89_8852b.ko"
  "rtw89_8852be.ko"
)

# Verificar que los módulos existen
for mod in "${MODULES[@]}"; do
  if [ ! -f "${SRC_DIR}/${mod}" ]; then
    echo "ERROR: No se encontró ${SRC_DIR}/${mod}. Compila primero con tools/build.sh"
    exit 1
  fi
done

mkdir -p "${TARGET_DIR}"
rm -f "${TARGET_DIR}"/*

for mod in "${MODULES[@]}"; do
  echo "Copiando y comprimiendo con CRC32 ${mod} -> ${TARGET_DIR}/"
  cp -f "${SRC_DIR}/${mod}" "${TARGET_DIR}/${mod}"
  xz -f --check=crc32 "${TARGET_DIR}/${mod}"
done

echo "Actualizando dependencias de módulos con depmod..."
depmod -a "${KVER}"

echo "Cargando controlador en el kernel..."
modprobe rtw89_8852be || true

echo ""
echo "=== ¡Instalación exitosa! ==="
echo "Verificación de depmod para rtw89_8852be:"
modinfo -F filename rtw89_8852be
echo ""
echo "Estado de la interfaz Wi-Fi:"
ip link show wlo1 || true
echo ""
echo "El controlador parcheado cargará automáticamente en cada arranque de este kernel."
echo "Para desinstalarlo y volver al original en cualquier momento ejecuta:"
echo "  sudo /home/fxiz/rtw89-hp-patch/tools/uninstall_system.sh"
