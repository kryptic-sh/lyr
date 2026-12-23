# Ask for Vulkan first on Windows?

2026-12-23

lyr asks for D3D12 first on Windows (`preferred_backend` in
`lyr_render::surface`), the owner's choice of 2026-10-18, made when only D3D12
gave a Win32 window the per-pixel transparency the bar needs. crcbl 0.17.2 gave
`crcbl-vk` that too (`ce452ab5`), on adapters with the external memory and
semaphore extensions. On pikr's picker crcbl measured Vulkan's first paint about
2.2x sooner and its presents about 27 % cheaper than D3D12's; lyr has no
recorded run on Vulkan on Windows.

- Keep D3D12 first.
- Ask for Vulkan first, or drop the preference and take crcbl's own order, after
  a run of lyr on each on the Windows machine.

Recommendation (not an answer): keep D3D12 until lyr has been measured on both;
it is what lyr has run on there, and crcbl's figures are from another program.
