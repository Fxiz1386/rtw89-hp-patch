# shellcheck shell=bash
# Funciones compartidas para detectar la red Wi-Fi activa (se carga con `source`).

# Archivo donde se registran las conexiones a las que se les aplicó BSSID lock,
# para que --restore sepa exactamente cuáles liberar.
BSSID_LOCK_STATE="/var/lib/rtw89-hp/bssid-locks"

# Imprime "NOMBRE<TAB>DISPOSITIVO" de la conexión Wi-Fi activa. Falla si no hay.
active_wifi() {
    nmcli -t -e no -f NAME,TYPE,DEVICE con show --active 2>/dev/null \
        | awk -F: -v OFS=: '$(NF-1) == "802-11-wireless" {
              dev = $NF; NF -= 2
              print $0 "\t" dev; found = 1; exit }
          END { exit !found }'
}

# BSSID (MAC del router) al que está asociada la interfaz $1.
current_bssid() {
    iw dev "$1" link 2>/dev/null | awk '/^Connected to/ { print toupper($3); exit }'
}

# SSID actual de la interfaz $1.
current_ssid() {
    iw dev "$1" link 2>/dev/null | sed -n 's/^[[:space:]]*SSID: //p' | head -n1
}

# Cuántos puntos de acceso distintos emiten el SSID $1 (según el último escaneo).
ssid_ap_count() {
    local ssid="$1"
    nmcli -t -e no -f BSSID,SSID dev wifi list --rescan no 2>/dev/null \
        | awk -v s="$ssid" '{ b = substr($0, 1, 17); rest = substr($0, 19)
              if (rest == s) seen[b] = 1 }
          END { n = 0; for (k in seen) n++; print n }'
}
