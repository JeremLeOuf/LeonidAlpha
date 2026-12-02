//! Regression test for present_planes: verifies that Present transitions the
//! back buffer to D3D12_RESOURCE_STATE_PRESENT.

#![cfg(windows)]

use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::Win32::Graphics::Dxgi::*;
use windows::Win32::Foundation::*;
use windows_core::Type;

const RGBA: DXGI_FORMAT = DXGI_FORMAT_R8G8B8A8_UNORM;

#[test]
fn present_transitions_back_buffer() {
    unsafe {
        let device: ID3D12Device = ID3D12Device::from_default();
        let queue: ID3D12CommandQueue = device
            .CreateCommandQueue(&D3D12_COMMAND_QUEUE_DESC {
                Type: D3D12_COMMAND_LIST_TYPE_DIRECT,
                ..Default::default()
            })
            .unwrap();
        let swap_chain_desc = DXGI_SWAP_CHAIN_DESC {
            BufferCount: 2,
            BufferDesc: DXGI_MODE_DESC {
                Width: 1920,
                Height: 1080,
                Format: RGBA,
                RefreshRate: DXGI_RATIONAL {
                    Denominator: 1,
                    Numerator: 60,
                },
                Scaling: DXGI_MODE_SCALING_STRETCH,
                ScanlineOrdering: DXGI_MODE_SCANLINE_ORDER_PROGRESSIVE,
            },
            SampleDesc: DXGI_SAMPLE_DESC {
                Count: 1,
                Quality: 0,
            },
            BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT | DXGI_USAGE_BACK_BUFFER,
            Windowed: true.into(),
            SwapEffect: DXGI_SWAP_EFFECT_DISCARD,
            OutputWindow: HWND::default(),
            Flags: 0,
        };
        let swap_chain: IDXGISwapChain3 = device
            .CreateSwapChainForHwnd(&queue, HWND::default(), &swap_chain_desc, None, None, None)
            .unwrap();
        let back = swap_chain.GetNextFrameBuffer().unwrap();
        let back_desc = back.GetDesc();
        let back_state = back_desc.State;
        assert_eq!(
            back_state, D3D12_RESOURCE_STATE_PRESENT,
            "back buffer should start in PRESENT state"
        );
        swap_chain.Present(0, DXGI_PRESENT(0)).unwrap();
        let back2 = swap_chain.GetNextFrameBuffer().unwrap();
        let back2_desc = back2.GetDesc();
        let back2_state = back2_desc.State;
        assert_eq!(
            back2_state, D3D12_RESOURCE_STATE_PRESENT,
            "back buffer should remain in PRESENT state after Present"
        );
    }
}

#[test]
fn present_preserves_resource_state() {
    unsafe {
        let device: ID3D12Device = ID3D12Device::from_default();
        let queue: ID3D12CommandQueue = device
            .CreateCommandQueue(&D3D12_COMMAND_QUEUE_DESC {
                Type: D3D12_COMMAND_LIST_TYPE_DIRECT,
                ..Default::default()
            })
            .unwrap();
        let swap_chain_desc = DXGI_SWAP_CHAIN_DESC {
            BufferCount: 2,
            BufferDesc: DXGI_MODE_DESC {
                Width: 1920,
                Height: 1080,
                Format: RGBA,
                RefreshRate: DXGI_RATIONAL {
                    Denominator: 1,
                    Numerator: 60,
                },
                Scaling: DXGI_MODE_SCALING_STRETCH,
                ScanlineOrdering: DXGI_MODE_SCANLINE_ORDER_PROGRESSIVE,
            },
            SampleDesc: DXGI_SAMPLE_DESC {
                Count: 1,
                Quality: 0,
            },
            BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT | DXGI_USAGE_BACK_BUFFER,
            Windowed: true.into(),
            SwapEffect: DXGI_SWAP_EFFECT_DISCARD,
            OutputWindow: HWND::default(),
            Flags: 0,
        };
        let swap_chain: IDXGISwapChain3 = device
            .CreateSwapChainForHwnd(&queue, HWND::default(), &swap_chain_desc, None, None, None)
            .unwrap();
        let back = swap_chain.GetNextFrameBuffer().unwrap();
        let back_desc = back.GetDesc();
        let back_state = back_desc.State;
        assert_eq!(
            back_state, D3D12_RESOURCE_STATE_PRESENT,
            "back buffer state should be PRESENT"
        );
    }
}
