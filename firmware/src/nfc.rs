use ch32_hal as hal;

use hal::gpio::{AnyPin, Level, Output, Input};
use hal::exti::ExtiInput;
use hal::prelude::*;
use hal::spi::Spi;
use hal::{peripherals, println, Peri};
use {ch32_hal as hal, panic_halt as _};

use st25r95::{
    iso14443a::TransmissionFlags,
    St25r95Spi,
    St25r95Gpio,
    St25r95,
};


struct nfcIoPins {
    ii: Output,
    io: ExtiInput,
}

struct nfcSpiPins {
    spi: Spi<'static, peripherals::SPI1, hal::mode::Blocking>,
}

impl nfcSpiPins {
    pub fn new(cs: Output<'static>, spi: Spi<'static, peripherals::SPI1, hal::mode::Blocking>) -> Self {
        cs.set_low();
        Self {
            spi,
        }
    }
}

impl St25r95Spi for nfcSpiPins {
    fn poll(&mut self, flags: PollFlags) -> Result<()> {
        // Assert CS, send the poll control byte, wait until the requested
        // flags are set, deassert CS. Time out with `Error::PollTimeout`.
        let _ = flags;
        Ok(())
    }

    fn reset(&mut self) -> Result<()> {
        // Assert CS, send the reset control byte, deassert CS
        Ok(())
    }

    fn send_command(&mut self, cmd: Command, data: &[u8], sod: bool) -> Result<()> {
        // Assert CS, send the control byte, the command byte, the one-byte
        // data length and the payload, then deassert CS
        let _ = (cmd, data, sod);
        Ok(())
    }

    fn read_data(&mut self) -> Result<ReadResponse> {
        // Assert CS, send the read control byte, clock out the status and
        // length bytes followed by the payload, deassert CS, then let
        // `ReadResponse::try_from` validate the frame
        ReadResponse::try_from([0x00, 0x00].as_slice())
    }

    fn read_echo(&mut self, buf: &mut [u8; ECHO_RESPONSE_MAX_LEN]) -> Result<usize> {
        // Assert CS, send the read control byte, clock out the Echo byte
        // and the frame that follows it when leaving Listen mode, then
        // deassert CS
        buf[0] = ECHO_BYTE;
        Ok(1)
    }

    fn flush(&mut self) -> Result<()> {
        // Drain whatever the chip is still holding, so the next response
        // cannot be mistaken for a stale one
        Ok(())
    }
}