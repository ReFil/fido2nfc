use ch32_hal as hal;

use hal::gpio::Output;
use hal::exti::ExtiInput;
use hal::spi::Spi;
use hal::{peripherals};
use hal::delay::Delay;
use heapless::Vec;
use embassy_time::{Duration, with_timeout};
use panic_halt as _;

use st25r95::{
    Command,
    Control,
    Error,
    PollFlags,
    ReadResponse,
    Result,
    St25r95Gpio,
    St25r95Spi,
    ECHO_BYTE,
    ECHO_RESPONSE_MAX_LEN,
    MAX_COMMAND_DATA_LEN,
    MAX_BUFFER_SIZE,
};

pub struct NfcIoPins {
    ii: Output<'static>,
    io: ExtiInput<'static>,
}

impl NfcIoPins {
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

impl St25r95Gpio for NfcIoPins {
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

pub struct NfcSpiPins {
    cs: Output<'static>,
    spi: Spi<'static, peripherals::SPI1, hal::mode::Blocking>,
}

impl NfcSpiPins {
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

impl St25r95Spi for NfcSpiPins {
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
        let mut txbuf: Vec<u8, 260> = Vec::new();
        let _ = txbuf.push(Control::Send as u8);
        let _ = txbuf.push(cmd as u8);

        let data_len = data.len() as u8;

        if cmd != Command::Echo {
            if sod {
                let _ = txbuf.push(data_len + 2);
                let _ = txbuf.push(0xF0);
                let _ = txbuf.push(data_len + 1);
            } else {
                let _ = txbuf.push(data_len);
            }
            let _ = txbuf.extend_from_slice(data);
        }
        self.write(&txbuf)?;
        Ok(())
    }

    fn read_data(&mut self) -> Result<ReadResponse> {
        // Assert CS, send the read control byte, clock out the status and
        // length bytes followed by the payload, deassert CS, then let
        // `ReadResponse::try_from` validate the frame
        self.cs.set_low();
        match self.spi.blocking_write(&[Control::Read as u8]){
            Ok(()) => {
            }
            Err(_) => {
                self.cs.set_high();
                return Err(Error::Spi);
            }
        }

        let mut hdr = [0u8; 2];
        match self.spi.blocking_read(&mut hdr){
            Ok(()) => {
            }
            Err(_) => {
                self.cs.set_high();
                return Err(Error::Spi);
            }
        }

        let len = ReadResponse::data_len(hdr);

        if len > MAX_BUFFER_SIZE {
            self.cs.set_high();
            return Err(Error::InvalidResponseLength { expected: MAX_BUFFER_SIZE, actual: len });
        }

        let mut rxbuf: Vec<u8, MAX_BUFFER_SIZE> = Vec::new();

        rxbuf.resize(len, 0).map_err(|_| Error::InvalidResponseLength { expected: MAX_BUFFER_SIZE, actual: len })?;

        match self.spi.blocking_read(&mut rxbuf){
            Ok(()) => {
                self.cs.set_high();
                Ok(ReadResponse {code: ReadResponse::code(hdr[0]), data: rxbuf })

            }
            Err(_) => {
                self.cs.set_high();
                return Err(Error::Spi);
            }
        }

    }

    fn read_echo(&mut self, buf: &mut [u8; ECHO_RESPONSE_MAX_LEN]) -> Result<usize> {
        // Assert CS, send the read control byte, clock out the Echo byte
        // and the frame that follows it when leaving Listen mode, then
        // deassert CS
        buf.fill(0x00);
        self.cs.set_low();
        match self.spi.blocking_write(&[Control::Read as u8]){
            Ok(()) => {
            }
            Err(_) => {
                self.cs.set_high();
                return Err(Error::Spi);
            }
        }
        match self.spi.blocking_read(buf){
            Ok(()) => {
                self.cs.set_high();
            }
            Err(_) => {
                self.cs.set_high();
                return Err(Error::Spi);
            }
        }
        if buf[0] != ECHO_BYTE {return Err(Error::EchoFailed);}
        Ok(if buf[1] == 0x85 { 3 } else { 1 })
    }

    fn flush(&mut self) -> Result<()> {
        // Drain whatever the chip is still holding, so the next response
        // cannot be mistaken for a stale one
        const ZEROES: [u8; st25r95::MAX_BUFFER_SIZE] = [0u8; st25r95::MAX_BUFFER_SIZE];
        self.write(&ZEROES)
    }
}

