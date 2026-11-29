#!/usr/bin/env bash
# Blindaje de NetworkManager: Evita que redes lejanas secuestren la conexión
# y le otorga máxima prioridad a Vasquez_5G

echo "=== Aplicando prioridad y desactivando autoconección en redes lejanas ==="
nmcli con mod "Vasquez_5G" connection.autoconnect-priority 100 2>/dev/null || echo "Vasquez_5G no encontrada"
nmcli con mod "Vasquez" connection.autoconnect-priority 50 2>/dev/null || true
nmcli con mod "COWIFI236285522/0" connection.autoconnect no 2>/dev/null || true
nmcli con mod "COWIFI211266013/0" connection.autoconnect no 2>/dev/null || true

echo "Configuración aplicada:"
nmcli -f NAME,AUTOCONNECT,AUTOCONNECT-PRIORITY con show | grep -E "Vasquez|COWIFI" || true
