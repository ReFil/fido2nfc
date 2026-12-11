use crate::nfc::comms::{NfcIoPins, NfcSpiPins};

use iso14443::type_a::{
    vec::FrameVec,
    Frame, PcdTransceiver,TypeAError
};
use st25r95::{FieldOn, Iso14443A, Reader, St25r95, Error as St25Error, St25r95Error};
use st25r95::iso14443a::{TransmissionFlags};

pub enum NfcError{
    CrcWrong,
    Timeout,
    FrameOverflow,
    Hw(St25Error),
    Iso14443A(TypeAError),
    Pcd,
    
}


impl NfcError {
    pub fn print(&self) -> &[u8]{
        match self {
            NfcError::CrcWrong => b"CRC Error\n",
            NfcError::Timeout => b"Timeout\n",
            NfcError::FrameOverflow => b"Received frame too long\n",
            NfcError::Hw(st25r95_error) => {
                match st25r95_error {
                    St25Error::Hw(err) => {
                        match err {
                            St25r95Error::EmdSOFerror23 => b"ST25 SOF 23\n",
                            St25r95Error::EmdSOFerror10 => b"ST25 SOF 210\n",
                            St25r95Error::EmdEgt => b"ST25 EGT\n",
                            St25r95Error::TrlTooBig => b"ST25 TR1 Big\n",
                            St25r95Error::TrlTooSmall => b"ST25 TR1 Small\n",
                            St25r95Error::Internal => b"ST25 Wrong frame\n",
                            St25r95Error::FrameRecvOK => b"ST25 Frame recv OK\n",
                            St25r95Error::InvalidCommandLength => b"ST25 invalid cmd len \n",
                            St25r95Error::InvalidProtocol => b"ST25 invalid protocol \n",
                            St25r95Error::UserStop => b"ST25 user stop \n",
                            St25r95Error::CommunicationError => b"SPI comms error\n",
                            St25r95Error::FrameTimeoutOrNoTag => b"No tag\n",
                            St25r95Error::InvalidSof => b"ST25 invalid SOF\n",
                            St25r95Error::RxBufferOverflow => b"ST25 rx buffer ovf\n",
                            St25r95Error::FramingError => b"ST25 framing error\n",
                            St25r95Error::EgtTimeout => b"ST25 EGT timeout\n",
                            St25r95Error::InvalidLength => b"ST25 invlid len\n",
                            St25r95Error::CrcError => b"ST25 CRC err\n",
                            St25r95Error::ReceptionLostWithoutEof => b"ST25 Reception lost no EOF\n",
                            St25r95Error::NoField => b"ST25 No field\n",
                            St25r95Error::UintByte => b"ST25 uintbyte\n",
                            St25r95Error::UnknownError(_) => b"ST25 unknown\n",
                        }
                    }
                    St25Error::Spi => todo!(),
                    St25Error::UTF8(utf8_error) => todo!(),
                    St25Error::Vec => todo!(),
                    St25Error::PollTimeout => todo!(),
                    St25Error::ResponseInProgress => todo!(),
                    St25Error::IdentificationError => todo!(),
                    St25Error::InternalBufferOverflow => todo!(),
                    St25Error::InvalidDataLen(_) => todo!(),
                    St25Error::InvalidModulationIndex(_) => todo!(),
                    St25Error::InvalidReceiverGain(_) => todo!(),
                    St25Error::InvalidDemodulatorSensitivity(_) => todo!(),
                    St25Error::InvalidLoadModulationIndex { load_modulation_index, min, max } => todo!(),
                    St25Error::InvalidRFU(_) => todo!(),
                    St25Error::InvalidU8Parameter { min, max, actual } => todo!(),
                    St25Error::InvalidResponseLength { expected, actual } => todo!(),
                    St25Error::InvalidReceptionFlags(_) => todo!(),
                    St25Error::InvalidWakeUpSource(_) => todo!(),
                    St25Error::CalibrationNeeded => todo!(),
                    St25Error::TagDetector { dac_ref, dac_guard } => todo!(),
                    St25Error::CalibTagDetectionFailed => todo!(),
                    St25Error::CalibTimeoutFailed => todo!(),
                    St25Error::CalibDacOutOfRange { dac_high, delta } => todo!(),
                    St25Error::InvalidAntiColState(_) => todo!(),
                    St25Error::InvalidCascadeLevelFilterCount(_) => todo!(),
                    St25Error::IdleNoWakeUpSource => todo!(),
                    St25Error::IdleConflictingWakeUpSources => todo!(),
                    St25Error::IdleFieldDetectionIncomplete => todo!(),
                    St25Error::IdleTagDetectionIncomplete => todo!(),
                    St25Error::IdleHibernateNeedsIrqIn => todo!(),
                    St25Error::IdleConflictingPowerStates => todo!(),
                    St25Error::EchoFailed => todo!(),
                }
            },
            NfcError::Iso14443A(type_aerror) => {
                match type_aerror {
                    TypeAError::InvalidLength => b"ISO invalid length",
                    TypeAError::UnknownOpcode(_) => b"ISO UnknownOpcode",
                    TypeAError::InvalidCrc(_) => b"ISO Invalid CRC",
                    TypeAError::InvalidBcc => b"ISO Invalid BRC",
                    TypeAError::UnknownSel => b"ISO unknown Sel",
                    TypeAError::InvalidPcb => b"ISO Invalid PCB",
                    TypeAError::BufferFull => b"buffer full",
                    TypeAError::LimitExceeded(_limit) => b"ISO limit exceeded",
                    TypeAError::Other => b"ISO other err",
                }
            },
            NfcError::Pcd => b"PCD Error\n",
        }
    }
}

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
                false
            ),
            
            Frame::Standard(framedata) => (                
                framedata.as_slice(), 
                TransmissionFlags::with_significant_bits(8).append_crc(),
                true
            )
        };
        let (resp, rxflags) = self.nfc.send_receive(data, flags).map_err(|e| NfcError::Hw(e))?;

        if crc_needed && rxflags.crc_error {
            return Err(NfcError::CrcWrong);
        }

        let body = if crc_needed {
            &resp[..resp.len().saturating_sub(2)]
        } else {
            resp.as_slice()
        };

        let mut out = FrameVec::new();
        out.extend_from_slice(&body).map_err(|_| NfcError::FrameOverflow)?;
        Ok(out)      
    }

    fn try_enable_hw_crc(&mut self) -> Result<(), NfcError> {
        // Enable hardware CRC if the chip supports it.
        // Return Err to fall back to software CRC.
        Ok(())
    }
}

