#!/usr/bin/env bash
# Monitor de tasas de enlace, señal por cadena y modulación en tiempo real

IFACE="${1:-wlo1}"

echo "=========================================================="
echo " Monitor de Enlace Wi-Fi: Interfaz $IFACE"
echo " (Presiona Ctrl+C para salir)"
echo "=========================================================="

while true; do
    clear
    echo "=== ESTADO DE ENLACE EN TIEMPO REAL ($(date +%H:%M:%S)) ==="
    iw dev "$IFACE" link 2>/dev/null
    
    echo -e "\n=== DETALLE DE ESTACIÓN Y SEÑAL POR ANTENA ==="
    iw dev "$IFACE" station dump 2>/dev/null | grep -E "signal|bitrate|expected throughput|rx drop misc"
    
    echo -e "\n=== MUESTREO DE VELOCIDAD DE TRANSFERENCIA (1 segundo) ==="
    python3 -c '
import time
def get_bytes():
    with open("/proc/net/dev") as f:
        for line in f:
            if "'"$IFACE"':" in line:
                p = line.split()
                idx_rx = 1 if p[0].endswith(":") else 2
                idx_tx = 9 if p[0].endswith(":") else 10
                return int(p[idx_rx]), int(p[idx_tx])
    return 0, 0
r1, t1 = get_bytes()
time.sleep(1)
r2, t2 = get_bytes()
rx_kbs = (r2 - r1) / 1024
tx_kbs = (t2 - t1) / 1024
print(f"Descarga actual: {rx_kbs:.2f} KB/s ({rx_kbs*8/1024:.2f} Mbps) | Subida: {tx_kbs:.2f} KB/s ({tx_kbs*8/1024:.2f} Mbps)")
'
    sleep 2
done
