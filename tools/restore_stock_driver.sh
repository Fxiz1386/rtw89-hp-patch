#!/usr/bin/env bash
# Restaura el controlador stock de Fedora

echo "=== Descargando módulos personalizados ==="
sudo modprobe -r rtw89_8852be rtw89_pci rtw89_8852b_common rtw89_8852b rtw89_core 2>/dev/null || true
sleep 1

echo "=== Recargando driver oficial del kernel ==="
sudo modprobe rtw89_8852be
sleep 2

ip -br link show dev wlo1 || true
echo "Driver oficial restaurado correctamente."
