# GPUI Direct3D compatibility layer

This experimental fork targets GPUI 0.3.11. The implementation is Windows
Direct3D-specific and must be ported against each GPUI revision.

## Runtime profiles

The D3D device feature level determines one indivisible resource/shader profile:

- Feature Level 10.1: typed instance buffers using DXGI_FORMAT_R32_UINT and the
  legacy HLSL source in src/shaders.hlsl (Shader Model 4.1).
- Feature Level 11.0/11.1: structured instance buffers and the pristine
  StructuredBuffer HLSL source in src/shaders_structured.hlsl (Shader Model 5.0).

The renderer passes the selected profile into each pipeline. Buffer creation,
SRV creation, initial shader creation and buffer growth all use the same
profile, preventing typed resources from being paired with structured shaders.

## Build outputs

The Windows release build compiles both shader families:

- Existing module symbols (for example QUAD_VERTEX_BYTES) contain typed,
  Shader Model 4.1 bytecode.
- STRUCTURED_ prefixed symbols contain structured, Shader Model 5.0 bytecode.

Debug builds compile the matching HLSL source at runtime and choose the shader
model from the same profile.

## Validation

- Feature-level policy tests: 2 passed, 0 failed.
- Release build of rf-app / rustyfiles: completed successfully.
- Both HLSL families compiled successfully through the Windows SDK compiler.
- Runtime validation remains pending on physical Feature Level 10.1 and 11.x
  adapters, including rendering and buffer-growth paths.

## Experimental artifact

The release executable is kept separate from the baseline installation:
experimental/rustyfiles-v1.2.2-dual-shader-gpu-compat.exe

SHA-256:
4805C1236A2B8658B782EAA2D87D59AF1658F1424A0A91A7A7189DCD99AD76DE

## Porting

For each GPUI version, verify device creation, feature-level detection, Rust
instance layouts, SRV descriptors, HLSL registers and entry points, generated
bytecode names, shader model targets, and all pipeline construction paths.
