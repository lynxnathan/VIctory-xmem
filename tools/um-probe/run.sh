#!/bin/bash
# Build and run the unified-memory page probe against the RADV built in deps/mesa.
# Run it after any change to the page-move path: it must print PASS.
set -euo pipefail
root=$(cd "$(dirname "$(readlink -f "$0")")/../.." && pwd)
so=$root/deps/mesa/build/src/amd/vulkan/libvulkan_radeon.so
[ -f "$so" ] || { echo "no $so: build Mesa first (./setup.sh mesa)"; exit 1; }
mkdir -p "$root/local/um-probe"
icd=$root/local/um-probe/icd.json
printf '{"file_format_version":"1.0.1","ICD":{"api_version":"1.4.363","library_arch":"64","library_path":"%s"}}\n' "$so" > "$icd"
cc -O2 -Wall -Wextra -o "$root/local/um-probe/um_probe" "$root/tools/um-probe/um_probe.c" -lvulkan -lpthread
VK_DRIVER_FILES=$icd VK_ICD_FILENAMES=$icd "$root/local/um-probe/um_probe"
