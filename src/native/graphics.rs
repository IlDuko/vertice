use egui_directx11::{Renderer, RendererOutput};
use windows::{
    Win32::{
        Foundation::*,
        Graphics::{
            Direct3D::*,
            Direct3D11::*,
            Dxgi::{Common::*, *},
        },
    },
    core::{Error, Result},
};

pub struct Graphics {
    renderer: Renderer,
    context: ID3D11DeviceContext,
    device: ID3D11Device,
    swap: IDXGISwapChain,
    size: (u32, u32),
    pub software: bool,
    #[cfg(test)]
    pub(crate) capture: Option<std::path::PathBuf>,
}

impl Graphics {
    pub fn new(hwnd: HWND, software: bool) -> Result<Self> {
        if !software && let Ok(graphics) = Self::create(hwnd, false) {
            return Ok(graphics);
        }
        Self::create(hwnd, true)
    }

    fn create(hwnd: HWND, software: bool) -> Result<Self> {
        let desc = DXGI_SWAP_CHAIN_DESC {
            BufferDesc: DXGI_MODE_DESC {
                Format: DXGI_FORMAT_R8G8B8A8_UNORM,
                ..Default::default()
            },
            SampleDesc: DXGI_SAMPLE_DESC {
                Count: 1,
                Quality: 0,
            },
            BufferUsage: DXGI_USAGE_RENDER_TARGET_OUTPUT,
            BufferCount: 2,
            OutputWindow: hwnd,
            Windowed: true.into(),
            SwapEffect: DXGI_SWAP_EFFECT_FLIP_DISCARD,
            ..Default::default()
        };
        let mut device = None;
        let mut context = None;
        let mut swap = None;
        let driver = if software {
            D3D_DRIVER_TYPE_WARP
        } else {
            D3D_DRIVER_TYPE_HARDWARE
        };
        // La ventana es válida hasta después del Drop de Graphics. COM conserva
        // sus propias referencias, todas usadas en el hilo que las creó.
        unsafe {
            D3D11CreateDeviceAndSwapChain(
                None,
                driver,
                HMODULE::default(),
                D3D11_CREATE_DEVICE_BGRA_SUPPORT,
                None,
                D3D11_SDK_VERSION,
                Some(&desc),
                Some(&mut swap),
                Some(&mut device),
                None,
                Some(&mut context),
            )?;
        }
        let device = device.ok_or_else(|| Error::from_hresult(E_FAIL))?;
        let swap = swap.ok_or_else(|| Error::from_hresult(E_FAIL))?;
        let context = context.ok_or_else(|| Error::from_hresult(E_FAIL))?;
        // DXGI no debe capturar Alt+Enter ni alterar el modo de pantalla.
        unsafe {
            let factory: IDXGIFactory = swap.GetParent()?;
            factory.MakeWindowAssociation(hwnd, DXGI_MWA_NO_ALT_ENTER)?;
        }
        let renderer = Renderer::new(&device)?;
        Ok(Self {
            renderer,
            context,
            device,
            swap,
            size: (0, 0),
            software,
            #[cfg(test)]
            capture: None,
        })
    }

    pub fn present(
        &mut self,
        ctx: &egui::Context,
        output: RendererOutput,
        size: (u32, u32),
    ) -> Result<()> {
        // Sin referencias al backbuffer anterior al redimensionar. El RTV se
        // crea sólo para el cuadro actual. El formato UNORM conserva la gamma de egui.
        unsafe {
            if self.size != size {
                self.context.ClearState();
                self.swap.ResizeBuffers(
                    0,
                    size.0,
                    size.1,
                    DXGI_FORMAT_UNKNOWN,
                    DXGI_SWAP_CHAIN_FLAG(0),
                )?;
                self.size = size;
            }
            let buffer: ID3D11Texture2D = self.swap.GetBuffer(0)?;
            let mut target = None;
            self.device
                .CreateRenderTargetView(&buffer, None, Some(&mut target))?;
            let target = target.ok_or_else(|| Error::from_hresult(E_FAIL))?;
            self.context
                .ClearRenderTargetView(&target, &[0.045, 0.055, 0.07, 1.]);
            self.renderer.render(&self.context, &target, ctx, output)?;
            #[cfg(test)]
            if let Some(path) = self.capture.take() {
                self.readback(&buffer, &path)?;
            }
            self.swap.Present(1, DXGI_PRESENT(0)).ok()
        }
    }
}

#[cfg(test)]
impl Graphics {
    /// Captura únicamente el render target de la prueba, sin leer el escritorio.
    fn readback(&self, buffer: &ID3D11Texture2D, path: &std::path::Path) -> Result<()> {
        let mut desc = D3D11_TEXTURE2D_DESC::default();
        // El recurso se mapea sólo para lectura. RowPitch puede incluir relleno.
        let mut bytes = Vec::new();
        unsafe {
            buffer.GetDesc(&mut desc);
            desc.Usage = D3D11_USAGE_STAGING;
            desc.CPUAccessFlags = D3D11_CPU_ACCESS_READ.0 as u32;
            desc.BindFlags = 0;
            desc.MiscFlags = 0;
            let mut staging = None;
            self.device
                .CreateTexture2D(&desc, None, Some(&mut staging))?;
            let staging = staging.unwrap();
            self.context.CopyResource(&staging, buffer);
            let mut mapped = D3D11_MAPPED_SUBRESOURCE::default();
            self.context
                .Map(&staging, 0, D3D11_MAP_READ, 0, Some(&mut mapped))?;
            for row in 0..desc.Height as usize {
                let first = mapped
                    .pData
                    .cast::<u8>()
                    .add(row * mapped.RowPitch as usize);
                bytes.extend_from_slice(std::slice::from_raw_parts(first, desc.Width as usize * 4));
            }
            self.context.Unmap(&staging, 0);
        }
        assert!(
            bytes
                .as_chunks::<4>()
                .0
                .iter()
                .any(|px| px[0] > 130 && px[2] > 130)
        );
        image::save_buffer(
            path,
            &bytes,
            desc.Width,
            desc.Height,
            image::ColorType::Rgba8,
        )
        .unwrap();
        Ok(())
    }
}

impl Drop for Graphics {
    fn drop(&mut self) {
        // Liberar el vínculo al backbuffer antes de recrear la cadena tras minimizar.
        unsafe {
            self.context.ClearState();
            self.context.Flush();
        }
    }
}
