use alloc::sync::Arc;
use core::{ffi, mem, sync::atomic::Ordering};

use glow::HasContext as _;
use wgpu_sync::atomic::AtomicBool;

type GetStringFun = unsafe extern "system" fn(name: ffi::c_uint) -> *const ffi::c_uchar;
type GetGraphicsResetStatusFun = unsafe extern "system" fn() -> ffi::c_uint;

/// Tells whether a reset of the GPU lost the context, which glow does not expose.
#[derive(Clone, Debug)]
pub(super) struct GraphicsReset {
    get_status: Option<GetGraphicsResetStatusFun>,
    /// Kept for every adapter on the context, as the driver may report a reset only once.
    lost: Arc<AtomicBool>,
}

impl GraphicsReset {
    /// Loads the functions of the current context, or `None` if it is lost already, as a new one can
    /// be while the driver still resets the GPU. `lost` is shared by everything that uses it.
    pub(super) unsafe fn load(
        lost: Arc<AtomicBool>,
        mut load: impl FnMut(&str) -> *const ffi::c_void,
    ) -> Option<(glow::Context, Self)> {
        if lost.load(Ordering::Acquire) {
            return None;
        }
        // glow panics if there is no version to read.
        let get_string = load("glGetString");
        if !get_string.is_null() {
            let get_string =
                unsafe { mem::transmute::<*const ffi::c_void, GetStringFun>(get_string) };
            if unsafe { get_string(glow::VERSION) }.is_null() {
                log::error!("The OpenGL context has no version, so it is lost");
                lost.store(true, Ordering::Release);
                return None;
            }
        }
        let gl = unsafe { glow::Context::from_loader_function(&mut load) };

        let version = gl.version();
        let version = (version.is_embedded, version.major, version.minor);
        // The loader may return a function that the context does not support.
        let get_status = status_fun_name(version, |name| gl.supported_extensions().contains(name))
            .map(load)
            .filter(|address| !address.is_null())
            .map(|address| unsafe {
                mem::transmute::<*const ffi::c_void, GetGraphicsResetStatusFun>(address)
            });
        log::debug!(
            "\tGraphics reset status: {}",
            if get_status.is_some() { "+" } else { "-" }
        );
        Some((gl, Self { get_status, lost }))
    }

    /// The context has to be current.
    pub(super) unsafe fn check(&self) -> Result<(), crate::DeviceError> {
        if self.lost.load(Ordering::Acquire) {
            return Err(crate::DeviceError::Lost);
        }
        let status = self
            .get_status
            .map_or(glow::NO_ERROR, |get_status| unsafe { get_status() });
        if status == glow::NO_ERROR {
            return Ok(());
        }
        log::error!("The OpenGL context was lost to a GPU reset, status 0x{status:X}");
        Err(self.lose())
    }

    /// Marks the context as lost for everything that uses it.
    pub(super) fn lose(&self) -> crate::DeviceError {
        self.lost.store(true, Ordering::Release);
        crate::DeviceError::Lost
    }
}

fn status_fun_name(
    (is_embedded, major, minor): (bool, u32, u32),
    supports: impl Fn(&str) -> bool,
) -> Option<&'static str> {
    let core = if is_embedded { (3, 2) } else { (4, 5) };
    if (major, minor) >= core || (!is_embedded && supports("GL_KHR_robustness")) {
        Some("glGetGraphicsResetStatus")
    } else if supports("GL_KHR_robustness") {
        Some("glGetGraphicsResetStatusKHR")
    } else if supports("GL_ARB_robustness") {
        Some("glGetGraphicsResetStatusARB")
    } else if supports("GL_EXT_robustness") {
        Some("glGetGraphicsResetStatusEXT")
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::status_fun_name;

    #[test]
    fn status_fun_is_named_as_the_context_supports_it() {
        const KHR: &str = "GL_KHR_robustness";
        const ARB: &str = "GL_ARB_robustness";
        const EXT: &str = "GL_EXT_robustness";
        let cases = [
            ((false, 4, 5), &[][..], Some("glGetGraphicsResetStatus")),
            ((false, 4, 4), &[], None),
            ((false, 3, 3), &[KHR, ARB], Some("glGetGraphicsResetStatus")),
            ((false, 3, 3), &[ARB], Some("glGetGraphicsResetStatusARB")),
            ((true, 3, 2), &[], Some("glGetGraphicsResetStatus")),
            ((true, 3, 1), &[], None),
            (
                (true, 3, 1),
                &[KHR, EXT],
                Some("glGetGraphicsResetStatusKHR"),
            ),
            ((true, 3, 0), &[EXT], Some("glGetGraphicsResetStatusEXT")),
            ((false, 3, 3), &[EXT], Some("glGetGraphicsResetStatusEXT")),
        ];
        for (version, extensions, name) in cases {
            assert_eq!(
                status_fun_name(version, |extension| extensions.contains(&extension)),
                name,
                "{version:?} {extensions:?}"
            );
        }
    }
}
