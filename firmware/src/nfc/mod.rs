mod reader;
mod comms;

use crate::LOGGING_PIPE;
pub use reader::NfcTransceiver;

pub use comms::{NfcIoPins, NfcSpiPins};

use iso14443::type_a::{
    activation::{activate, ActivationError},
    pcd::{Pcd, PcdError},
    vec::FrameVec,
    Cid, Frame, Fsdi, PcdTransceiver,
};

use embassy_time::Timer;

use arrform::{arrform, ArrForm};

#[embassy_executor::task]
pub async fn nfc_task(
    mut transciever: NfcTransceiver
) {
    loop {
         let _ = talk_to_card(&mut transciever);
         Timer::after_millis(50).await;

    }
}

pub struct NfcError;

fn talk_to_card(t: &mut NfcTransceiver) -> Result<(), NfcError> {
    // ISO14443-3A: detect tag, resolve UID
    let activation = activate(t).map_err(|_| NfcError)?;

    let af = arrform!(64, "UID: {:02x?}", activation.uid.as_slice());
    let _ = LOGGING_PIPE.try_write(af.as_bytes());

    // Only proceed to ISO14443-4 if the tag supports it
    if !activation.sak.iso14443_4_compliant {
        let _ = LOGGING_PIPE.try_write(b"Tag does not support ISO14443-4");
        return Ok(());
    }

    // ISO14443-4: RATS/ATS negotiation, open a session
    let cid = Cid::new(0).unwrap();
    let (mut pcd, ats) = Pcd::connect(t, Fsdi::Fsd256, cid)
        .map_err(|_| NfcError)?;
    let af = arrform!(64,"ATS: {ats:?}");
    let _ = LOGGING_PIPE.try_write(af.as_bytes());

    // Exchange an APDU (e.g. SELECT application)
    let select_apdu = [0x00, 0xA4, 0x04, 0x00, 0x07,
        0xD2, 0x76, 0x00, 0x00, 0x85, 0x01, 0x01, 0x00];
    let response = pcd.exchange(&select_apdu)
        .map_err(|_| NfcError)?;
    let af = arrform!(64,"Response: {:02x?}", response.as_slice());
    let _ = LOGGING_PIPE.try_write(af.as_bytes());
    // Clean up
    pcd.deselect().map_err(|_| NfcError)?;
    Ok(())
}