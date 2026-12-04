use ch32_hal as hal;

use hal::gpio::{AnyPin, Level, Output, Input};
use hal::exti::ExtiInput;
use hal::prelude::*;
use hal::spi::Spi;
use hal::{peripherals, println, Peri};
use hal::delay::Delay;
use embassy_time::{Duration, with_timeout};
use panic_halt as _;

use st25r95::{
    iso14443a::TransmissionFlags,
    Command,
    Control,
    Error,
    LFOFreq,
    PollFlags,
    ReadResponse,
    Result,
    St25r95Gpio,
    St25r95Spi,
    WakeUpSource,
    ECHO_BYTE,
    ECHO_RESPONSE_MAX_LEN,
    MAX_COMMAND_DATA_LEN,
};


pub struct nfcIoPins {
    ii: Output<'static>,
    io: ExtiInput<'static>,
}

impl nfcIoPins {
    pub fn new(ii: Output<'static>, io: ExtiInput<'static>) -> Self {
        Self {
            ii, io
        }
    }

    async fn wait_for_interrupt(&mut self, _timeout:u32) -> core::result::Result<(), ()> {
        match with_timeout(Duration::from_millis(_timeout.into()), self.io.wait_for_falling_edge()).await {
            Ok(()) => {
                return Ok(());
            }
            Err(_) => {
                return Err(());
            }
        }
    }
}

impl St25r95Gpio for nfcIoPins {
    fn irq_in_pulse_low(&mut self) {
        self.ii.set_high();
        Delay.delay_us(10);
        self.ii.set_low();
        Delay.delay_us(10);
        self.ii.set_high();
        Delay.delay_us(10000);

    }

    fn wait_irq_out_falling_edge(&mut self, _timeout: u32) -> core::result::Result<(), ()> {
        embassy_futures::block_on(self.wait_for_interrupt(_timeout))
    }
}

pub struct nfcSpiPins {
    cs: Output<'static>,
    spi: Spi<'static, peripherals::SPI1, hal::mode::Blocking>,
}

impl nfcSpiPins {
    pub fn new(cs: Output<'static>, spi: Spi<'static, peripherals::SPI1, hal::mode::Blocking>) -> Self {
        Self {
            cs, spi
        }
    }

    fn write(&mut self, data: &[u8]) -> Result<()> {
        self.cs.set_low();
        match self.spi.blocking_write(&data) {
            Ok(()) => {
                self.cs.set_high();
                return Ok(());
            }
            Err(_) => {
                self.cs.set_high();
                return Err(Error::Spi);
            }
        }
    }
}

impl St25r95Spi for nfcSpiPins {
    fn poll(&mut self, flags: PollFlags) -> Result<()> {
        // Assert CS, send the poll control byte, wait until the requested
        // flags are set, deassert CS. Time out with `Error::PollTimeout`.
        let mut curr_flags = [Control::Poll as u8, Control::Poll as u8];
        self.cs.set_low();
        match self.spi.blocking_transfer_in_place(&mut curr_flags) {
            Ok(()) => {
                self.cs.set_high();
                match PollFlags::from_bits_truncate(curr_flags[1]).contains(flags) {
                    true => Ok(()),
                    false => Err(Error::PollTimeout),
                }
            }
            Err(_) => {
                self.cs.set_high();
                return Err(Error::Spi);
            }
        }
        
    }

    fn reset(&mut self) -> Result<()> {
        // Assert CS, send the reset control byte, deassert CS
        self.write(&[Control::Reset as u8])?;
        Delay.delay_ms(3);
        Ok(())
        
    }

    fn send_command(&mut self, cmd: Command, data: &[u8], sod: bool) -> Result<()> {
        // Assert CS, send the control byte, the command byte, the one-byte
        // data length and the payload, then deassert CS
        if data.len() > MAX_COMMAND_DATA_LEN {
            return Err(Error::InvalidDataLen(data.len()));
        }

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
        const ZEROES: [u8; st25r95::MAX_BUFFER_SIZE] = [0u8; st25r95::MAX_BUFFER_SIZE];
        self.write(&ZEROES)
    }
}