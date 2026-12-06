use crate::nfc::{NfcError, comms::{NfcIoPins, NfcSpiPins}};

use iso14443::type_a::{
    activation::{activate, ActivationError},
    pcd::{Pcd, PcdError},
    vec::FrameVec,
    Cid, Frame, Fsdi, PcdTransceiver,
};
use st25r95::{FieldOn, Iso14443A, Reader, St25r95};
use st25r95::iso14443a::{TransmissionFlags};


/// Dummy PCD transceiver — replace with your real hardware driver
/// (e.g. SPI to an NXP PN532 or ST25R3916).
pub struct NfcTransceiver{
    nfc: St25r95<NfcSpiPins, NfcIoPins, FieldOn, Reader, Iso14443A>
}

impl NfcTransceiver{
    pub fn new (nfc: St25r95<NfcSpiPins, NfcIoPins, FieldOn, Reader, Iso14443A>) -> Self {
        Self{
            nfc
        }
    }
}

impl PcdTransceiver for NfcTransceiver {
    type Error = NfcError;

    fn transceive(&mut self, _frame: &Frame) -> Result<FrameVec, NfcError> {


        // Send frame bytes over SPI/I2C/UART, return the PICC response.
        let (data, flags, crc_needed) = match _frame {
            Frame::Short(framedata) => (                
                framedata.as_slice(), 
                TransmissionFlags::with_significant_bits(7),
                false
            ),
            
            Frame::BitOriented(framedata) => (                
                framedata.as_slice(), 
                TransmissionFlags::with_significant_bits(8),
                true
            ),
            
            Frame::Standard(framedata) => (                
                framedata.as_slice(), 
                TransmissionFlags::with_significant_bits(8).append_crc(),
                false
            )
        };
        let (resp, rxflags) = self.nfc.send_receive(data, flags).map_err(|_| NfcError)?;

        if crc_needed && rxflags.crc_error {
            return Err(NfcError);
        }

        let mut out = FrameVec::new();
        out.extend_from_slice(&resp).map_err(|_| NfcError)?;
        Ok(out)      
    }

    fn try_enable_hw_crc(&mut self) -> Result<(), NfcError> {
        // Enable hardware CRC if the chip supports it.
        // Return Err to fall back to software CRC.
        Ok(())
    }
}

