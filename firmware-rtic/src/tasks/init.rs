use embassy_stm32::{
    bind_interrupts,
    dma,
    peripherals,
    usart::{
        self,
        UartRx,
        Config as UartConfig,
        Parity,
    },
    mode::Async,
    rcc::{
        Hse,
        HseMode,
        Pll,
        PllSource,
        PllPreDiv,
        PllMul,
        PllDiv,
        Sysclk,
    },
    Config as EmbassyConfig,
    time::Hertz,
};

use polystar_control::controllers::RemoteController;
use polystar_drivers::remote::Remote;
use input::input_map::InputMap;

use crate::{
    config::action_bindings::BINDINGS,
    tasks::app::input_watchdog,
    tasks::app::handle_remote,
};

use super::app::{
    init,
};

// Embassy owns the UART and DMA interrupt handlers.
// RTIC must not also bind these interrupt vectors.
bind_interrupts!(struct Irqs {
    UART5 => usart::InterruptHandler<peripherals::UART5>;
    DMA1_STREAM0 => dma::InterruptHandler<peripherals::DMA1_CH0>;
});

pub struct Hardware {
    pub system_clock_hz: u32,
    pub uart5_rx: UartRx<'static, Async>,
}

pub struct Context {
    pub hardware: Hardware,
    pub remote_controller: RemoteController,
    pub input_map: InputMap,
}

const HSE_HZ: u32 = 25_000_000;
const PLL_M: u32 = 25;    // PLL input = 1 MHz
const PLL_N: u32 = 256;   // VCO = 256 MHz
const PLL_P: u32 = 4;     // SYSCLK = 64 MHz (must be even)
pub const SYSTEM_CLOCK_HZ: u32 = HSE_HZ / PLL_M * PLL_N / PLL_P;

fn configure_clocks() -> EmbassyConfig {
    let mut config = EmbassyConfig::default();

    config.rcc.hse = Some(Hse {
        freq: Hertz(HSE_HZ),
        mode: HseMode::Oscillator,
    });

    config.rcc.pll1 = Some(Pll {
        source: PllSource::HSE,
        prediv: PllPreDiv::DIV25,
        mul: PllMul::MUL256,
        divp: Some(PllDiv::DIV4),
        divq: None,
        divr: None,
    });

    config.rcc.sys = Sysclk::PLL1_P;

    config
}

fn configure_uart5(device: embassy_stm32::Peripherals) -> UartRx<'static, Async> {
    // Configure UART5 RX.
    let mut uart_config = UartConfig::default();

    uart_config.baudrate = 100_000;
    uart_config.parity = Parity::ParityEven;

    let uart5_rx = UartRx::new(
        device.UART5,
        device.PD2,
        device.DMA1_CH0,
        Irqs,
        uart_config,
    )
    .expect("Failed to initialize UART5");

    defmt::println!("UART5 configured");

    uart5_rx
}

fn configure_hardware(device: embassy_stm32::Peripherals) -> Hardware {
    // Configure UART5 RX.
    let uart5_rx = configure_uart5(device);

    defmt::println!("Initializing STM32H723...");
    defmt::println!("System clock: {} Hz", SYSTEM_CLOCK_HZ);

    Hardware {
        system_clock_hz: SYSTEM_CLOCK_HZ,
        uart5_rx
    }
}

pub fn task_init(cx: init::Context) -> Context{

    // Configure HSE and PLL before initializing peripherals.
    let clock_config = configure_clocks();

    let device = embassy_stm32::init(clock_config);

    let hardware = configure_hardware(device);

    super::Mono::start(cx.core.SYST, hardware.system_clock_hz);

    input_watchdog::spawn()
        .expect("Failed to spawn watchdog");


    handle_remote::spawn()
        .expect("Failed to spawn handle remote.");


    let remote_controller = RemoteController::new(
        Remote::new(),
    );

    Context {
        hardware,
        remote_controller,
        input_map: InputMap::new(BINDINGS),
    }
}