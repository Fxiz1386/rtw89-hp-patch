#!/usr/bin/env bash
# Script para extraer y desensamblar tablas ACPI (DSDT) para buscar parámetros RF de HP

OUT_DIR="$(dirname "$0")/../docs/acpi"
mkdir -p "$OUT_DIR"

echo "=== Extrayendo tablas ACPI a $OUT_DIR ==="
if [ "$EUID" -ne 0 ]; then
    echo "Nota: Se requieren permisos de superusuario para leer /sys/firmware/acpi/tables/"
    sudo cp /sys/firmware/acpi/tables/DSDT "$OUT_DIR/DSDT.dat" 2>/dev/null || cp /sys/firmware/acpi/tables/DSDT "$OUT_DIR/DSDT.dat"
    sudo chmod 666 "$OUT_DIR/DSDT.dat" 2>/dev/null || true
else
    cp /sys/firmware/acpi/tables/DSDT "$OUT_DIR/DSDT.dat"
fi

if command -v iasl >/dev/null 2>&1; then
    echo "Desensamblando DSDT con iasl..."
    iasl -d "$OUT_DIR/DSDT.dat"
    echo "Tablas desensambladas en $OUT_DIR/DSDT.dsl"
else
    echo "iasl no está instalado. Para desensamblar ejecuta: sudo dnf install acpica-tools"
fi
