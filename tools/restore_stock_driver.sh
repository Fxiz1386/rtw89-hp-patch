#!/usr/bin/env bash
# Restaura el controlador stock de Fedora

echo "=== Descargando módulos personalizados ==="
sudo rmmod rtw89_8852be 2>/dev/null || true
sudo rmmod rtw89_8852b 2>/dev/null || true
sudo rmmod rtw89_8852b_common 2>/dev/null || true
sudo rmmod rtw89_pci 2>/dev/null || true
sudo rmmod rtw89_core 2>/dev/null || true
sleep 1

echo "=== Recargando driver oficial del kernel ==="
sudo modprobe rtw89_8852be
sleep 2

ip -br link show dev wlo1 2>/dev/null || ip -br link show
echo "Driver oficial restaurado correctamente."
