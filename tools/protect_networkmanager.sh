#!/usr/bin/env bash
# Blindaje de NetworkManager: da prioridad de autoconexión a una red y,
# opcionalmente, desactiva la autoconexión de redes lejanas/no deseadas.
#
# Uso:
#   protect_networkmanager.sh                         # prioriza la red Wi-Fi activa
#   protect_networkmanager.sh -c "MiRed"              # prioriza una red concreta
#   protect_networkmanager.sh -p 80 --no-auto "Red1" --no-auto "Red2"
set -e

PROJECT_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
# shellcheck source=lib/active_wifi.sh
source "${PROJECT_ROOT}/tools/lib/active_wifi.sh"

CONN=""
PRIORITY=100
NO_AUTO=()

while [ $# -gt 0 ]; do
    case "$1" in
        -c|--connection) CONN="$2"; shift 2 ;;
        -p|--priority)   PRIORITY="$2"; shift 2 ;;
        --no-auto)       NO_AUTO+=("$2"); shift 2 ;;
        -h|--help)       sed -n '2,8p' "$0"; exit 0 ;;
        *) echo "Opción desconocida: $1" >&2; exit 1 ;;
    esac
done

if [ -z "$CONN" ]; then
    if ! IFS=$'\t' read -r CONN _ < <(active_wifi); then
        echo "No hay ninguna conexión Wi-Fi activa. Usa -c \"NombreDeRed\"." >&2
        exit 1
    fi
fi

echo "=== Prioridad ${PRIORITY} para '${CONN}' ==="
nmcli con mod "$CONN" connection.autoconnect-priority "$PRIORITY"

for net in "${NO_AUTO[@]}"; do
    if nmcli con mod "$net" connection.autoconnect no 2>/dev/null; then
        echo "Autoconexión desactivada: ${net}"
    else
        echo "No existe la conexión: ${net}" >&2
    fi
done

echo ""
echo "Conexiones Wi-Fi guardadas:"
nmcli -f NAME,TYPE,AUTOCONNECT,AUTOCONNECT-PRIORITY con show | awk 'NR == 1 || $0 ~ /wifi/'
