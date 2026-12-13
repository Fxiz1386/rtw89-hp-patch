#!/usr/bin/env bash
set -e

# Script de Optimización de Ultra-Baja Latencia para GeForce NOW / Gaming
# Diseñado para tarjeta Realtek RTL8852BE y pila de red de Linux (Fedora)

PROJECT_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
# shellcheck source=lib/active_wifi.sh
source "${PROJECT_ROOT}/tools/lib/active_wifi.sh"
MODPROBE_FILE="/etc/modprobe.d/rtw89-low-latency.conf"
SYSCTL_FILE="/etc/sysctl.d/99-geforce-now-latency.conf"

if [ "$1" == "--restore" ]; then
    echo "=== Restaurando configuración estándar de latencia ==="
    if [ "$EUID" -ne 0 ]; then
        echo "Requiere sudo para restaurar."
        exec sudo bash "$0" "$@"
    fi
    rm -f "$MODPROBE_FILE"
    if [ -f /etc/modprobe.d/rtw89.conf ]; then
        echo "NOTA: /etc/modprobe.d/rtw89.conf también desactiva PS/ASPM; bórralo si quieres el ahorro de energía original."
    fi
    rm -f "$SYSCTL_FILE"
    sysctl --system >/dev/null 2>&1 || true
    # Liberar el BSSID lock de las conexiones registradas y de la activa
    {
        [ -f "$BSSID_LOCK_STATE" ] && cat "$BSSID_LOCK_STATE"
        active_wifi | cut -f1
    } | sort -u | while IFS= read -r conn; do
        [ -n "$conn" ] || continue
        nmcli con mod "$conn" 802-11-wireless.bssid "" 2>/dev/null \
            && echo "BSSID lock liberado en: $conn"
    done
    rm -f "$BSSID_LOCK_STATE"
    echo "[OK] Configuración estándar restaurada."
    exit 0
fi

echo "=== Aplicando Optimización de Ultra-Baja Latencia para GeForce NOW ==="

if [ "$EUID" -ne 0 ]; then
    echo "Este script requiere privilegios de superusuario (sudo)."
    exec sudo bash "$0" "$@"
fi

# 1. Driver Realtek rtw89: Desactivar suspensión de radio y estados PCIe ASPM L1/L1SS
echo "1. Configurando driver rtw89 en modo 'Zero Sleep / Max Response'..."
cat <<EOF > "$MODPROBE_FILE"
# Configuración para Ultra-Baja Latencia y Cero Jitter (GeForce NOW)
# Evita micro-suspensiones del chip de radio y del bus PCIe
options rtw89_core disable_ps_mode=y
options rtw89_pci disable_aspm_l1=y disable_aspm_l1ss=y disable_clkreq=y
EOF

# 2. Kernel Sysctl: Optimizar cola de recepción UDP y reducción de jitter (Busy Polling)
echo "2. Optimizando parámetros del kernel para streaming UDP en tiempo real..."
cat <<EOF > "$SYSCTL_FILE"
# Optimización de buffer UDP para streaming de video 60/120 FPS
net.core.rmem_default = 1048576
net.core.rmem_max = 16777216
net.ipv4.udp_rmem_min = 16384
net.core.netdev_max_backlog = 10000
net.core.netdev_budget = 600
net.core.netdev_budget_usecs = 4000

# Reducción de jitter: sondeo activo de paquetes en socket (Low Latency Polling)
net.core.busy_read = 50
net.core.busy_poll = 50

# TCP BBR y Fast Open (para canales de control y entrada)
net.ipv4.tcp_fastopen = 3
net.ipv4.tcp_slow_start_after_idle = 0
EOF

sysctl -p "$SYSCTL_FILE"

# 3. NetworkManager: Bloquear BSSID de la red activa (solo si tiene un único router)
echo "3. Bloqueando BSSID de la red Wi-Fi activa..."
if IFS=$'\t' read -r CONN IFACE < <(active_wifi); then
    SSID="$(current_ssid "$IFACE")"
    BSSID="$(current_bssid "$IFACE")"
    APS="$(ssid_ap_count "$SSID")"
    if [ -z "$BSSID" ]; then
        echo "   [OMITIDO] No se pudo leer el BSSID de ${IFACE}."
    elif [ "${APS:-0}" -gt 1 ]; then
        echo "   [OMITIDO] '${SSID}' tiene ${APS} puntos de acceso: bloquear el BSSID"
        echo "             impediría el roaming entre ellos. Se deja libre."
    else
        nmcli con mod "$CONN" 802-11-wireless.bssid "$BSSID"
        mkdir -p "$(dirname "$BSSID_LOCK_STATE")"
        grep -qxF "$CONN" "$BSSID_LOCK_STATE" 2>/dev/null || echo "$CONN" >> "$BSSID_LOCK_STATE"
        echo "   [OK] '${CONN}' fijada al router ${BSSID}."
    fi
else
    echo "   [OMITIDO] No hay ninguna conexión Wi-Fi activa."
fi

echo ""
echo "=== ¡Optimizaciones aplicadas exitosamente! ==="
echo "Los parámetros del kernel y NetworkManager ya están activos."
echo "Los parámetros del driver (rtw89) se aplicarán al recargar el driver o reiniciar."
echo "Para revertir estos cambios en cualquier momento: sudo $0 --restore"
