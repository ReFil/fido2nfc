
use core::iter::once;
use smart_leds::SmartLedsWrite;
use smart_leds::hsv::hsv2rgb;
use ws2812_delay::Ws2812;

use crate::LED_CHANNEL;

#[embassy_executor::task]
pub async fn led_task(mut led: Ws2812<ch32_hal::delay::Delay, ch32_hal::gpio::Output<'static>>) {
    let receiver = LED_CHANNEL.receiver();

    loop {
        let desired_colour = receiver.receive().await;
        let _ = led.write(once(hsv2rgb(desired_colour)));
    }
}