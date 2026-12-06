# Run configuration — Nadine, Jason's house (2026-12-06)

## Hardware and stack

```
GPU:       00.0 VGA compatible controller: Advanced Micro Devices, Inc. [AMD/ATI] Navi 48 [Radeon RX 9070/9070 XT/9070 GRE] (rev c0)
  ReBAR:   BAR 0: current size: 16GB, supported: 256MB 512MB 1GB 2GB 4GB 8GB 16GB
CPU:       AMD Ryzen 7 5800X 8-Core Processor
RAM:       30 GiB
Kernel:    7.3.4-070304-generic
OS:        Ubuntu 26.04.1 LTS
Commit:    65718c2 (fix/kbm-input)
Runtime:   /usr/share/steam/compatibilitytools.d/proton-cachyos-slr
```

## run.conf (the live settings for this run)

GAME path omitted.

```sh
VICTORY_PRESET=ultra
VICTORY_FULLSCREEN=1
VICTORY_PAGES_SEEN=0
VICTORY_OUTPUT=2560x1440
VICTORY_FSR_4K=balanced
VICTORY_FIDELITYFX_FRAMEGEN=0
VICTORY_CARD_KEPT_MB=4096
VICTORY_BVH_BUILDER=0
VICTORY_LOD_SCALE=0.5
VICTORY_SMALL_CULL=2.5
VICTORY_VEHICLE_LOD_BIAS=0.5
```

## This run (local/run/nadine-40fps.log)

```
samples=401 avg_fps=36.7 median_fps=39.8 avg_frame_ms=28.0 min_fps=16.9 max_fps=41.0 avg_preparing_ms=4.6 avg_copy_ms=1.6
long frames >50ms: 1499
  of those 50-100ms: 1499
  above 100ms:       0
```

## Change after this run

The frame cap was taken out (`VICTORY_FRAME_INTERVAL_MS` unset: uncapped). With it, the same
settings measure 37.3 fps average (run F). The settings as they then stood are kept in
`profiles/5800x-rx9070xt-32gb.conf`.

## Caveat: ReBAR

The smooth run may owe more to a random reboot than to the settings: the card exposes
Resizable BAR and this boot has BAR 0 at 16 GB. Both tonight's session families logged a
16 GB reach (`card_mb_for_title` 4016 with 12 GiB kept, then 12208 with 4 GiB kept), so
ReBAR was already on for every measurement — but any comparison against a session before
the reboot can differ for that reason alone. Check with:

```sh
lspci -vv -s 0000:0b:00.0 | grep -m1 "BAR 0: current size"   # 16GB = ReBAR on
VICTORY_LOG=info ./run.sh play | grep "unified memory: title graphics"
```

## Bench runs (120 s each, `VICTORY_BENCH_KEEP`)

| run | dir | avg | 1% low | slowest | fastest |
|---|---|---|---|---|---|
| 20261205-205542-rt | 2560x1440 | 29.2 | 17.6 | 21.0 | 33.7 |
| 20261205-210206-nort | 2560x1440 | 33.7 | 18.4 | 19.4 | 39.7 |
| 20261205-210823-nort | 2560x1440 | 37.3 | 21.4 | 24.4 | 41.0 |
| 20261205-211445-nort | 2560x1440 | 38.5 | 23.1 | 25.7 | 40.6 |
| 20261205-212114-nort | 2560x1440 | 29.9 | 27.0 | 24.8 | 30.7 |
| 20261205-212746-nort | 2560x1440 | 35.5 | 19.9 | 24.9 | 41.4 |
