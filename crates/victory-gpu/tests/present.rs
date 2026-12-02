#![allow(dead_code)]

use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::Graphics::Direct3D::*;

// Test that D3D12CreateDevice compiles
fn create_device() -> windows::core::Result<()> {
    let mut result: Option<ID3D12Device> = None;
    unsafe {
        D3D12CreateDevice(None, D3D_FEATURE_LEVEL_12_0, &mut result)
    }
}
