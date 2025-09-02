use core::marker::PhantomData;
use core::pin::Pin;

use ra_fsp_sys::generated::{fsp_err_t, ioport_api_t, ioport_cfg_t, bsp_io_port_pin_t, bsp_io_level_t};

pub unsafe trait IoPort {
    fn open(self: Pin<&mut Self>, conf: &'static ioport_cfg_t) -> Result<(), fsp_err_t>;
    fn close(self: Pin<&mut Self>) -> Result<(), fsp_err_t>;
    fn pin_write(self: Pin<&mut Self>, pin: bsp_io_port_pin_t, level: bsp_io_level_t) -> Result<(), fsp_err_t>;
    fn pin_read(self: Pin<&mut Self>, pin: bsp_io_port_pin_t) -> Result<bsp_io_level_t, fsp_err_t>;
    fn c_api(&self) -> &'static ioport_api_t;
}


trait IoPortT {

}

impl<T> IoPortT for T where T: IoPort {

}

pub struct IoPin<'a, P> where P: IoPort {
    port: &'a P,
    _marker: PhantomData<&'a ()>,
    pin: bsp_io_port_pin_t
}


// SAFETY: the raw pointer contained in this is never written to by the FSP functions
unsafe impl Send for IoPin<'_, _> {}
pub struct IoPinRequest<'a, P>(IoPin<'a, P>) where P: IoPort;


#[derive(Debug)]
pub struct IoPinError(fsp_err_t);
impl embedded_hal::digital::Error for IoPinError {
    fn kind(&self) -> ErrorKind {
        ErrorKind::Other
    }
}

impl embedded_hal::digital::ErrorType for IoPin<'_> {
    type Error = IoPinError;
}

impl embedded_hal::digital::OutputPin for IoPin<'_> {
    #[inline(always)]
    fn set_low(&mut self) -> Result<(), Self::Error> {
        self.set_state(PinState::Low)
    }

    #[inline(always)]
    fn set_high(&mut self) -> Result<(), Self::Error> {
        self.set_state(PinState::High)
    }

    fn set_state(&mut self, state: PinState) -> Result<(), Self::Error> {
        match state {
            PinState::High => BSP_IO_LEVEL_HIGH,
            PinState::Low => BSP_IO_LEVEL_LOW
        }.map_err(|e| IoPinError(e))
    }
}

impl IoPin<'_> {
    fn read(&mut self) -> Result<PinState, IoPinError> {
        let mut res: bsp_io_level_t = 0;
        let err = fsp_try!(R_IOPORT_PinRead(self.p_ctrl, self.pin, &mut res as *mut _));
        err.map(|_| match res {
            BSP_IO_LEVEL_LOW => PinState::Low,
            _ => PinState::High,
        }).map_err(|e| IoPinError(e))
    }

    fn reconfigure(&mut self, cfg: u32) -> Result<(), fsp_err_t> {
        fsp_try!(R_IOPORT_PinCfg(self.p_ctrl, self.pin, cfg))
    }
}

impl embedded_hal::digital::InputPin for IoPin<'_> {
    #[inline(always)]
    fn is_high(&mut self) -> Result<bool, Self::Error> {
        self.read().map(|state| state == PinState::High)
    }

    #[inline(always)]
    fn is_low(&mut self) -> Result<bool, Self::Error> {
        self.read().map(|state| state == PinState::Low)
    }
}