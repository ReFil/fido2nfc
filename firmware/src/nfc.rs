use hal::gpio::{AnyPin, Level, Output, Input};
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
    io: Input,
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