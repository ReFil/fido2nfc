use crate::nfc::comms::{NfcIoPins, NfcSpiPins};

use iso14443::type_a::{
    vec::FrameVec,
    Frame, PcdTransceiver,TypeAError
};
use st25r95::{FieldOn, Iso14443A, Reader, St25r95, Error as St25Error, St25r95Error};
use st25r95::iso14443a::{TransmissionFlags};

use crate::LOGGING_PIPE;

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
                    St25Error::Spi => b"SPI Err\n",
                    St25Error::UTF8(_utf8_error) => b"UTF8 Err\n",
                    St25Error::Vec => b"Vec Err\n",
                    St25Error::PollTimeout => b"Poll Timeout Err\n",
                    St25Error::ResponseInProgress => b"response in prog Err\n",
                    St25Error::IdentificationError => b"Identification Err\n",
                    St25Error::InternalBufferOverflow => b"Buffer oflow\n",
                    St25Error::InvalidDataLen(_) => b"Invalid len Err\n",
                    St25Error::InvalidModulationIndex(_) => b"Mod index Err\n",
                    St25Error::InvalidReceiverGain(_) => b"Invalid gain Err\n",
                    St25Error::InvalidDemodulatorSensitivity(_) => b"demod sensitivity Err\n",
                    St25Error::InvalidLoadModulationIndex { load_modulation_index, min, max } => b"Mod index error\n",
                    St25Error::InvalidRFU(_) => b"RFU Err\n",
                    St25Error::InvalidU8Parameter { min, max, actual } => b"U8 param Err\n",
                    St25Error::InvalidResponseLength { expected, actual } => b"Invalid resp length\n",
                    St25Error::InvalidReceptionFlags(_) => b"invalid flags\n",
                    St25Error::InvalidWakeUpSource(_) => b"InvalidWakeUpSource\n",
                    St25Error::CalibrationNeeded => b"CalibrationNeeded\n",
                    St25Error::TagDetector { dac_ref: _, dac_guard: _ } => b"TagDetector\n",
                    St25Error::CalibTagDetectionFailed => b"CalibTagDetectionFailed\n",
                    St25Error::CalibTimeoutFailed => b"CalibTimeoutFailed\n",
                    St25Error::CalibDacOutOfRange { dac_high: _, delta: _ } => b"CalibDacOutOfRange\n",
                    St25Error::InvalidAntiColState(_) => b"InvalidAntiColState\n",
                    St25Error::InvalidCascadeLevelFilterCount(_) => b"InvalidCascadeLevelFilterCount\n",
                    St25Error::IdleNoWakeUpSource => b"IdleNoWakeUpSource\n",
                    St25Error::IdleConflictingWakeUpSources => b"IdleConflictingWakeUpSources\n",
                    St25Error::IdleFieldDetectionIncomplete => b"IdleFieldDetectionIncomplete\n",
                    St25Error::IdleTagDetectionIncomplete =>b"IdleTagDetectionIncomplete\n",
                    St25Error::IdleHibernateNeedsIrqIn => b"IdleHibernateNeedsIrqIn\n",
                    St25Error::IdleConflictingPowerStates => b"IdleConflictingPowerStates\n",
                    St25Error::EchoFailed => b"EchoFailed\n",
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

