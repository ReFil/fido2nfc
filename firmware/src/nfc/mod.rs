mod reader;
mod comms;

use crate::LOGGING_PIPE;
pub use reader::{NfcTransceiver, NfcError};

pub use comms::{NfcIoPins, NfcSpiPins};
use smart_leds::hsv::Hsv;

use crate::LED_CHANNEL;

use iso14443::type_a::{
    self, Cid, Fsdi, activation::activate, pcd::Pcd,
};

use embassy_time::Timer;

use arrform::{arrform, ArrForm};

#[embassy_executor::task]
pub async fn nfc_task(
    mut transciever: NfcTransceiver
) {
    loop {
         match talk_to_card(&mut transciever) {
            Ok(_) => {let _  = LED_CHANNEL.try_send(Hsv {
                    hue: 120,
                    sat: 255,
                    val: 5,
                    }
                );
            },
            Err(err) => {LOGGING_PIPE.try_write(err.print()).unwrap();
            let _  = LED_CHANNEL.try_send(Hsv {
                    hue: 0,
                    sat: 255,
                    val: 5,
                    }
                );
            },
        }
         //let _ = LOGGING_PIPE.try_write(b"in NFC task\n\r");
         Timer::after_millis(500).await;

    }
}

fn talk_to_card(t: &mut NfcTransceiver) -> Result<(), NfcError> {
    // ISO14443-3A: detect tag, resolve UID
    
    match activate(t) {
        Ok(activation) => {

            let af = arrform!(64, "UID: {:02x?}\n", activation.uid.as_slice());
            let _ = LOGGING_PIPE.try_write(af.as_bytes());
            if !activation.sak.iso14443_4_compliant {
                let _ = LOGGING_PIPE.try_write(b"Tag does not support ISO14443-4\n");
                return Ok(());
            }
        }
        Err(err) => {
            match err {
                type_a::activation::ActivationError::PcdTransceiver(err) => {
                    return Err(err);
                },   
                type_a::activation::ActivationError::Protocol(type_aerror) => {
                    let err = NfcError::Iso14443A(type_aerror);
                    return Err(err);
                },
            };

            

        }

    };





    // ISO14443-4: RATS/ATS negotiation, open a session
    let cid = Cid::new(0).unwrap();
    let (mut pcd, ats) = match Pcd::connect(t, Fsdi::Fsd256, cid) {
        Ok((pcd, ats)) => {
            let af = arrform!(64,"ATS: {ats:?}");
            let _ = LOGGING_PIPE.try_write(af.as_bytes());  
            (pcd, ats)},
        Err(err) => {
            match err {
            type_a::PcdError::PcdTransceiver(e) => {
                LOGGING_PIPE.try_write(b"PCD error\n").unwrap();
                LOGGING_PIPE.try_write(e.print()).unwrap();
                LOGGING_PIPE.try_write(b"\n").unwrap();

                return Err(e)},
            type_a::PcdError::Protocol(type_aerror) => {

                let e = NfcError::Iso14443A(type_aerror);
                return Err(e)
            },
            }
        },
    };
       


/*
    // Exchange an APDU (e.g. SELECT application)
    let select_apdu = [0x00, 0xA4, 0x04, 0x00, 0x07,
        0xD2, 0x76, 0x00, 0x00, 0x85, 0x01, 0x01, 0x00];
    let response = pcd.exchange(&select_apdu)
        .map_err(|_| NfcError::Pcd)?;
    let af = arrform!(64,"Response: {:02x?}", response.as_slice());
    let _ = LOGGING_PIPE.try_write(af.as_bytes());
    // Clean up*/
    pcd.deselect().map_err(|_| NfcError::Pcd)?;
    Ok(())
}