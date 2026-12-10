use embedded_hal::serial::Read;
use rtic::Mutex;
use rtic_monotonics::Monotonic;
use stm32h7xx_hal::nb::Error;
use rtic_monotonics::fugit::ExtU32;
use polystar_control::controllers::RemoteEvent;

use input::{
    input_state::InputState,
    input::Input,
    input_value::InputValue,
};

use super::{
    app::{
        input_watchdog,
        handle_remote,
        interrupt_uart5
    },
    Mono,
};

pub fn task_uart5_interrupt(cx: &mut interrupt_uart5::Context) -> () {
    loop {
        let result = cx.local.uart5_rx.read();
        match result {
            Ok(byte) => {
                if let Err(_error) = cx.local.uart5_sender.try_send(byte) {
                    defmt::warn!("UART RX channel full");
                }
            },

            Err(Error::WouldBlock) => break,
            
            Err(Error::Other(_error)) => {
                defmt::warn!("UART receive error");
                break;
            },
        }
    }
}

pub async fn task_handle_remote(cx: &mut handle_remote::Context<'_>) -> ! {
    loop {
        let result = cx.local.uart5_receiver.recv().await;

        match result {
            Ok(byte) => {
                const DEFAULT_INPUT: InputValue = InputValue::Boolean(false);
                const DEFAULT_INPUT_STATE: InputState = InputState::new(DEFAULT_INPUT);

                let now = Mono::now();
                let mut is_frame_ready = false;
                let mut inputs = [DEFAULT_INPUT_STATE; Input::COUNT];

                cx.shared.remote_controller.lock(|controller| {
                    let event = controller.handle_byte(byte, now);
                    match event {
                        RemoteEvent::FrameProcessed => {
                            defmt::trace!("Frame processed");
                            inputs = controller.get_inputs().clone();
                            is_frame_ready = true;
                        },
                        RemoteEvent::InvalidFrame => {
                            defmt::warn!("Invalid frame received");
                        },
                        RemoteEvent::Incomplete => {
                            defmt::trace!("Incomplete frame received");
                        }
                    }
                });

                if is_frame_ready {
                    continue;
                }

                cx.shared.input_map.lock(|input_map| {
                    input_map.update(&inputs, now);
                });
            },

            Err(_) => continue,
        }
    }
}

pub async fn task_input_watchdog(cx: &mut input_watchdog::Context<'_>) -> ! {
    loop {
        Mono::delay(1000.millis()).await;
        cx.shared.remote_controller.lock(|controller| {
            let now = Mono::now();
            controller.watchdog(now);
        });
    }
}