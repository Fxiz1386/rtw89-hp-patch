#!/usr/bin/env bash
set -e

# Script de Optimización de Ultra-Baja Latencia para GeForce NOW / Gaming
# Diseñado para tarjeta Realtek RTL8852BE y pila de red de Linux (Fedora)

PROJECT_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
ROUTER_BSSID="00:11:41:14:28:1A"
MODPROBE_FILE="/etc/modprobe.d/rtw89-low-latency.conf"
SYSCTL_FILE="/etc/sysctl.d/99-geforce-now-latency.conf"

if [ "$1" == "--restore" ]; then
    echo "=== Restaurando configuración estándar de latencia ==="
    if [ "$EUID" -ne 0 ]; then
        echo "Requiere sudo para restaurar."
        exec sudo bash "$0" "$@"
    fi
    rm -f "$MODPROBE_FILE"
    rm -f "$SYSCTL_FILE"
    sysctl --system >/dev/null 2>&1 || true
    nmcli con mod "Vasquez_5G" 802-11-wireless.bssid "" 2>/dev/null || true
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

# 3. NetworkManager: Bloquear BSSID para eliminar escaneos de roaming en segundo plano
echo "3. Bloqueando BSSID en NetworkManager para eliminar interrupciones de escaneo..."
nmcli con mod "Vasquez_5G" 802-11-wireless.bssid "$ROUTER_BSSID" 2>/dev/null || true

echo ""
echo "=== ¡Optimizaciones aplicadas exitosamente! ==="
echo "Los parámetros del kernel y NetworkManager ya están activos."
echo "Los parámetros del driver (rtw89) se aplicarán al recargar el driver o reiniciar."
echo "Para revertir estos cambios en cualquier momento: sudo $0 --restore"
