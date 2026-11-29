#!/usr/bin/env bash
set -e

# Instalador DKMS para rtw89-hp
# Registra el módulo en el sistema para que se recompile automáticamente
# en futuras actualizaciones del kernel de Fedora (dnf update kernel).

PKG_NAME="rtw89-hp"
PKG_VER="1.0"
SRC_DIR="/usr/src/${PKG_NAME}-${PKG_VER}"
PROJECT_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

echo "=== Configurando DKMS para ${PKG_NAME}-${PKG_VER} ==="

if [ "$EUID" -ne 0 ]; then
  echo "Este script requiere privilegios de superusuario (sudo)."
  exec sudo bash "$0" "$@"
fi

if ! command -v dkms >/dev/null 2>&1; then
  echo "DKMS no está instalado en el sistema. Instalándolo con dnf..."
  dnf install -y dkms
fi

echo "Copiando fuentes a ${SRC_DIR}..."
rm -rf "${SRC_DIR}"
mkdir -p "${SRC_DIR}"
cp -r "${PROJECT_ROOT}/upstream/wireless-next/drivers/net/wireless/realtek/rtw89/"* "${SRC_DIR}/"
cp "${PROJECT_ROOT}/dkms.conf" "${SRC_DIR}/dkms.conf"

echo "Registrando módulo en DKMS..."
dkms remove "${PKG_NAME}/${PKG_VER}" --all 2>/dev/null || true
dkms add "${PKG_NAME}/${PKG_VER}"

echo "Compilando e instalando con DKMS..."
dkms build "${PKG_NAME}/${PKG_VER}"
dkms install "${PKG_NAME}/${PKG_VER}"

echo ""
echo "=== ¡DKMS configurado exitosamente! ==="
dkms status "${PKG_NAME}/${PKG_VER}"
