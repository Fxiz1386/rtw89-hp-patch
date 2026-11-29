#!/usr/bin/env bash
# Descarga las fuentes oficiales de rtw89 compatibles con el kernel en ejecución (7.x)
# directamente desde el repositorio oficial del kernel (wireless-next)

TARGET_DIR="$(cd "$(dirname "$0")/.." && pwd)/src"
mkdir -p "$TARGET_DIR"

BASE_URL="https://git.kernel.org/pub/scm/linux/kernel/git/wireless/wireless-next.git/plain/drivers/net/wireless/realtek/rtw89"

FILES=(
    "core.c" "core.h" "mac80211.c" "mac80211.h" "mac.c" "mac.h" "mac_be.c" "mac_be.h"
    "phy.c" "phy.h" "phy_be.c" "phy_be.h" "fw.c" "fw.h" "cam.c" "cam.h" "sar.c" "sar.h"
    "debug.c" "debug.h" "chan.c" "chan.h" "coex.c" "coex.h" "regd.c" "regd.h" "efuse.c" "efuse.h"
    "pci.c" "pci.h" "pci_be.c"
    "rtw8852b.c" "rtw8852b.h" "rtw8852b_table.c" "rtw8852b_rfk.c" "rtw8852b_rfk.h" "rtw8852b_rfk_table.c" "rtw8852b_btc.c" "rtw8852b_btc.h"
    "rtw8852be.c"
    "Makefile"
)

echo "=== Descargando fuentes de rtw89 (wireless-next / kernel 7.x) a $TARGET_DIR ==="
for file in "${FILES[@]}"; do
    echo -n "Descargando $file... "
    curl -s -f "$BASE_URL/$file" -o "$TARGET_DIR/$file"
    if [ $? -eq 0 ]; then
        echo "OK"
    else
        echo "FALLÓ"
    fi
done

echo "Descarga completa."
