use rtic::app;
use rtic_monotonics::systick::prelude::*;

use time::clocks::SYSTICK_FREQUENCY_HZ;

mod control;
mod init;
mod input;
mod idle;

systick_monotonic!(Mono, SYSTICK_FREQUENCY_HZ);

defmt::timestamp!("{=u32}", {
    Mono::now().ticks()
});

#[app(
    device = embassy_stm32::pac,
    peripherals = false,
    dispatchers = [
        ETH,
        ETH_WKUP
    ]
)]
mod app {
    use embassy_stm32::{
        mode::Async,
        usart::UartRx,
    };
    use polystar_control::controllers::RemoteController;
    use input::input_map::InputMap;
    use rtic_sync::{channel::*, make_channel};
    
    const UART5_CHANNEL_CAPACITY: usize = 128;

    #[shared]
    struct Shared {
        // Shared state between tasks (if needed)
        // Add action states to decouple the input task from the main control loop
        remote_controller: RemoteController,
        input_map: InputMap,
    }

    #[local]
    struct Local {
        // Task-local state
        // Example: wheel_motors: [MotorDriver; 4],
        // Example: timer: Timer<pac::TIM2>,
        // Add subsystems states (data, speed, position, etc.)
        // Add powermanagement states (battery, power supply, etc.)
        uart5_rx: UartRx<'static, Async>, // Remote uart rx buffer,
        uart5_sender: Sender<'static, u8, UART5_CHANNEL_CAPACITY>,
        uart5_receiver: Receiver<'static, u8, UART5_CHANNEL_CAPACITY>
    }

    #[init]
    fn init(cx: init::Context) -> (Shared, Local) {
        let context = super::init::task_init(cx);

        let (uart5_sender, uart5_receiver) = make_channel!(u8, UART5_CHANNEL_CAPACITY);

        (
            Shared {
                remote_controller: context.remote_controller,
                input_map: context.input_map,
            }, 
            Local {
                uart5_rx: context.hardware.uart5_rx,
                uart5_receiver,
                uart5_sender
            },
        )
    }

    #[idle]
    fn idle(cx: idle::Context) -> ! {
        super::idle::task_idle(cx)
    }

    #[task(
        priority = 2,
        local = [
            uart5_rx,
            uart5_sender,
        ]
    )]
    async fn receive_uart5(
        mut cx: receive_uart5::Context
    ) {
        super::input::task_uart5_receive(&mut cx).await;
    }

    #[task(
        priority = 2,
        shared = [
            remote_controller,
            input_map,
        ],
        local = [
            uart5_receiver,
        ],
    )]
    async fn handle_remote(mut cx: handle_remote::Context) -> () {
        super::input::task_handle_remote(&mut cx).await;
    }

    #[task(
        priority = 1,
        shared = [
            remote_controller
        ],
    )]
    async fn input_watchdog(mut cx: input_watchdog::Context) -> ! {
        super::input::task_input_watchdog(&mut cx).await;
    }

    #[task(
        priority = 1,
        shared = [
            input_map
        ],
    )]
    async fn control(mut cx: control::Context) -> ! {
        super::control::task_control(&mut cx).await;
    }
}
