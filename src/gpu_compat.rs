use windows::Win32::Graphics::Direct3D::{
    D3D_FEATURE_LEVEL, D3D_FEATURE_LEVEL_11_0, D3D_FEATURE_LEVEL_11_1,
};

/// Representation used by the instance-buffer SRV and matching HLSL shader.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum InstanceBufferFormat {
    /// Typed Buffer<uint> backed by DXGI_FORMAT_R32_UINT (Feature Level 10.x).
    TypedR32Uint,
    /// StructuredBuffer<T> backed by a structured D3D11 buffer (Feature Level 11.x).
    Structured,
}

/// Capabilities derived from the D3D device's negotiated feature level.
#[derive(Clone, Copy, Debug)]
pub(crate) struct GpuCapabilities {
    pub(crate) feature_level: D3D_FEATURE_LEVEL,
    pub(crate) supports_structured_buffers: bool,
    pub(crate) instance_buffer_format: InstanceBufferFormat,
}

impl GpuCapabilities {
    pub(crate) fn feature_level(&self) -> D3D_FEATURE_LEVEL {
        self.feature_level
    }

    pub(crate) fn from_feature_level(feature_level: D3D_FEATURE_LEVEL) -> Self {
        let supports_structured_buffers = matches!(
            feature_level,
            D3D_FEATURE_LEVEL_11_0 | D3D_FEATURE_LEVEL_11_1
        );

        Self {
            feature_level,
            supports_structured_buffers,
            instance_buffer_format: if supports_structured_buffers {
                InstanceBufferFormat::Structured
            } else {
                InstanceBufferFormat::TypedR32Uint
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::Graphics::Direct3D::D3D_FEATURE_LEVEL_10_1;

    #[test]
    fn feature_level_10_1_selects_typed_buffers() {
        let caps = GpuCapabilities::from_feature_level(D3D_FEATURE_LEVEL_10_1);
        assert!(!caps.supports_structured_buffers);
        assert_eq!(
            caps.instance_buffer_format,
            InstanceBufferFormat::TypedR32Uint
        );
    }

    #[test]
    fn feature_level_11_selects_structured_buffers() {
        for level in [D3D_FEATURE_LEVEL_11_0, D3D_FEATURE_LEVEL_11_1] {
            let caps = GpuCapabilities::from_feature_level(level);
            assert!(caps.supports_structured_buffers);
            assert_eq!(
                caps.instance_buffer_format,
                InstanceBufferFormat::Structured
            );
        }
    }
}
