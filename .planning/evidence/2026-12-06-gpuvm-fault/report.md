# GPU VM fault — feat/nadine-60, 2026-12-06 07:35 UTC

First crash after merging 9 perf PRs and enabling #596's switches.

```
[Sun Dec  6 04:35:27 2026] amdgpu 0000:0b:00.0: [gfxhub] page fault (src_id:0 ring:157 vmid:7 pasid:16760)
[Sun Dec  6 04:35:27 2026] amdgpu 0000:0b:00.0:   in page starting at address 0x000080002593b000 from client 10
[Sun Dec  6 04:35:27 2026] amdgpu 0000:0b:00.0: [gfxhub] page fault (src_id:0 ring:157 vmid:7 pasid:16760)
[Sun Dec  6 04:35:27 2026] amdgpu 0000:0b:00.0:   in page starting at address 0x000080002593b000 from client 10
[Sun Dec  6 04:35:27 2026] amdgpu 0000:0b:00.0: [gfxhub] page fault (src_id:0 ring:157 vmid:7 pasid:16760)
[Sun Dec  6 04:35:27 2026] amdgpu 0000:0b:00.0:   in page starting at address 0x000080002593b000 from client 10
[Sun Dec  6 04:35:29 2026] amdgpu 0000:0b:00.0: ring gfx_0.0.0 timeout, signaled seq=49544993, emitted seq=49544995
[Sun Dec  6 04:35:29 2026] amdgpu 0000:0b:00.0: [drm] device wedged, but no recovery needed
```

```
radv/amdgpu: The CS has been cancelled because the context is lost. This context is innocent.
radv: GPUVM fault detected at address 0x80002593b000.
	 CLIENT_ID: (SQC (data)) 0xa
	 MORE_FAULTS: 1
	 WALKER_ERROR: 5
	 PERMISSION_FAULTS: 3
	 MAPPING_ERROR: 1
2026-12-06T07:35:29.992555Z ERROR victory_gpu::host: host GPU device removed after 20 submissions sent ahead of 224 lists; device removed: 0x887A0005; a diagnostics build with VICTORY_D3D12_DEBUG=1 names the command
VIctory: host GPU failure: host GPU device removed after 20 submissions sent ahead of 224 lists; device removed: 0x887A0005; a diagnostics build with VICTORY_D3D12_DEBUG=1 names the command
```

Address `0x80002593b000`, client `SQC (data)`, `WALKER_ERROR 5`, `MAPPING_ERROR 1`: a shader read a VA with no valid mapping. The build had `VICTORY_RESIDENCY_STICKY=1 VICTORY_KICK_SPLIT=64` on (#596, opt-in page-move churn) and the texture PRs #655/#665/#666.
