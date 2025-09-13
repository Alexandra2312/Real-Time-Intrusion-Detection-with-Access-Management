#![no_std]
#![no_main]

use embassy_executor::Spawner;
use embassy_rp::gpio::{Input, Output, Level, Pull};
use embassy_time::{Duration, Timer};
use {defmt_rtt as _, panic_probe as _};
use embassy_sync::pipe::Reader;
//use embassy_usb::class::cdc_acm::Reader;
//use embassy_usb::class::cdc_acm::Sender;


#[derive(Clone, Copy, PartialEq, Eq)]
enum ArmState {
    Disarmed,
    Armed,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum VisitorDecision {
    Pending,
    Approve,
    Deny,
}

struct Servo<'a> {
    pin: Output<'a>,

    min_us: u32,
    max_us: u32,
    frame_us: u32,
}

impl<'a> Servo<'a> {
    fn new(pin: Output<'a>) -> Self {
        Self {
            pin,
            min_us: 1000,
            max_us: 2000,
            frame_us: 20_000,
        }
    }

    fn us_for_angle(&self, angle_deg: u16) -> u32 {
        let angle = core::cmp::min(angle_deg, 180) as u32;
        self.min_us + (self.max_us - self.min_us) * angle / 180
    }

    async fn pulse(&mut self, high_us: u32) {
    
        self.pin.set_high();
        Timer::after(Duration::from_micros(high_us as u64)).await;
        self.pin.set_low();
        let low_us = self.frame_us.saturating_sub(high_us);
        Timer::after(Duration::from_micros(low_us as u64)).await;
    }

    async fn move_to(&mut self, angle_deg: u16, hold_ms: u32) {
        
        let high_us = self.us_for_angle(angle_deg);
        let frames = (hold_ms / 20).max(1);
        for _ in 0..frames {
            self.pulse(high_us).await;
        }
    }

    async fn unlock(&mut self) {
        self.move_to(90, 800).await;  // move to "unlock"
    }

    async fn lock(&mut self) {
        self.move_to(0, 800).await;   // move back to "lock"
    }
}


async fn notify_motion_detected() {
    defmt::info!("Notify: Motion detected near entryway");
}

async fn notify_visitor_prompt() {
    defmt::info!("Notify: Visitor prompt (Unlock?)");
}

async fn notify_intruder_alert() {
    defmt::warn!("Notify: Intruder Alert!");
}

async fn contact_security_services() {
    defmt::warn!("Escalation: contacting security services (stub)");
}

async fn poll_visitor_decision() -> VisitorDecision {
    VisitorDecision::Pending
}

// ------------------------------------------------------------------------
use embassy_rp::bind_interrupts;
use embassy_rp::usb::{Driver, InterruptHandler};
use embassy_rp::peripherals::USB;

bind_interrupts!(struct Irqs {
    USBCTRL_IRQ => InterruptHandler<USB>;
});

#[embassy_executor::task]

async fn usb_task(
    mut device: embassy_usb::UsbDevice<'static, embassy_rp::usb::Driver<'static, embassy_rp::peripherals::USB>>
) {
    device.run().await;
}


use embassy_usb::class::cdc_acm::State;
use static_cell::StaticCell;
static SERIAL_STATE: StaticCell<State<'static>> = StaticCell::new();

static CONFIG_DESCRIPTOR: StaticCell<[u8; 256]> = StaticCell::new();
static BOS_DESCRIPTOR: StaticCell<[u8; 256]> = StaticCell::new();
static MSOS_DESCRIPTOR: StaticCell<[u8; 256]> = StaticCell::new();
static CONTROL_BUF: StaticCell<[u8; 256]> = StaticCell::new();

#[embassy_executor::main]
async fn main(spawner: Spawner) {
    let p = embassy_rp::init(Default::default());

    // Inputs
    let pir_pin = Input::new(p.PIN_15, Pull::Down);
    let vibration_pin = Input::new(p.PIN_14, Pull::Down);
    let button = Input::new(p.PIN_20, Pull::Up);

    // Outputs
    let mut led_green = Output::new(p.PIN_16, Level::Low);
    let mut led_red   = Output::new(p.PIN_17, Level::Low);
    let mut led_blue  = Output::new(p.PIN_19, Level::Low);
    let mut buzzer    = Output::new(p.PIN_18, Level::Low);

    // Servo
    let servo_pin = Output::new(p.PIN_21, Level::Low);
    let mut servo = Servo::new(servo_pin);
    servo.lock().await;

    // USB Serial Setup
    let usb_driver = Driver::new(p.USB, Irqs);
    let mut config = embassy_usb::Config::new(0x1209, 0x0001); // Replace with your VID/PID
    config.manufacturer = Some("Maria");
    config.product = Some("Smart Entry");
    config.serial_number = Some("001");


    let config_descriptor = CONFIG_DESCRIPTOR.init([0u8; 256]);
    let bos_descriptor = BOS_DESCRIPTOR.init([0u8; 256]);
    let msos_descriptor = MSOS_DESCRIPTOR.init([0u8; 256]);
    let control_buf = CONTROL_BUF.init([0u8; 256]);

    let mut builder = embassy_usb::Builder::new(
        usb_driver,
        config,
        config_descriptor,
        bos_descriptor,
        msos_descriptor,
        control_buf,
    );

 //}


    let serial_state = SERIAL_STATE.init(State::new());
    let mut serial = embassy_usb::class::cdc_acm::CdcAcmClass::new(&mut builder, serial_state, 64);

    let usb = builder.build();
    spawner.spawn(usb_task(usb)).unwrap();


    // System state
    let mut arm_state = ArmState::Armed;
    let mut visitor_decision = VisitorDecision::Pending;

    let mut last_pir = false;
    let mut last_vibration = false;
    let mut last_button = true;

    defmt::info!("System booting...");
    Timer::after(Duration::from_millis(500)).await;
    defmt::info!("System ready. State: Armed.");

    loop {
        // Read inputs
        let pir_now = pir_pin.is_high();
        let vib_now = vibration_pin.is_high();
        let button_now = button.is_high();

        match arm_state {
            ArmState::Armed => led_blue.set_high(),
            ArmState::Disarmed => led_blue.set_low(),
        }

        if pir_now && !last_pir {
            defmt::info!("Event: Motion detected");
            led_green.set_high();
            notify_motion_detected().await;
        }
        if !pir_now && last_pir {
            led_green.set_low();
        }

        if vib_now && !last_vibration {
            defmt::warn!("Event: Intruder vibration detected");
            led_red.set_high();
            buzzer.set_high();
            notify_intruder_alert().await;
            contact_security_services().await;
            Timer::after(Duration::from_millis(1500)).await;
            buzzer.set_low();
        }
        if !vib_now && last_vibration {
            led_red.set_low();
        }

        if !button_now && last_button {
            defmt::info!("Event: Visitor button pressed");
            notify_visitor_prompt().await;
            visitor_decision = VisitorDecision::Pending;
        }

        if matches!(visitor_decision, VisitorDecision::Pending) {
            let decision = poll_visitor_decision().await;
            if decision != VisitorDecision::Pending {
                visitor_decision = decision;
                match visitor_decision {
                    VisitorDecision::Approve => {
                        defmt::info!("Decision: APPROVE");
                        servo.unlock().await;
                        led_green.set_high();
                        Timer::after(Duration::from_millis(800)).await;
                        led_green.set_low();
                        Timer::after(Duration::from_secs(3)).await;
                        servo.lock().await;
                        defmt::info!("Door relocked");
                    }
                    VisitorDecision::Deny => {
                        defmt::info!("Decision: DENY");
                        led_red.set_high();
                        buzzer.set_high();
                        Timer::after(Duration::from_millis(1200)).await;
                        buzzer.set_low();
                        led_red.set_low();
                    }
                    VisitorDecision::Pending => {}
                }
            }
        }

        // Serial command handling
    
        let mut buf = [0u8; 64];
        if let Ok(n) = serial.read_packet(&mut buf).await {
            if let Ok(cmd) = core::str::from_utf8(&buf[..n]) {
                match cmd.trim() {
                    "unlock" => {
                        defmt::info!("Serial: Unlock");
                        servo.unlock().await;
                        led_green.set_high();
                        Timer::after(Duration::from_millis(800)).await;
                        led_green.set_low();
                        Timer::after(Duration::from_secs(3)).await;
                        servo.lock().await;
                    }
                    "deny" => {
                        defmt::info!("Serial: Deny");
                        led_red.set_high();
                        buzzer.set_high();
                        Timer::after(Duration::from_millis(1200)).await;
                        buzzer.set_low();
                        led_red.set_low();
                    }
                    "emergency" => {
                        defmt::warn!("Serial: Emergency");
                        contact_security_services().await;
                        led_red.set_high();
                        buzzer.set_high();
                        Timer::after(Duration::from_millis(1500)).await;
                        buzzer.set_low();
                        led_red.set_low();
                    }
                    "status" => {
                        defmt::info!("Serial: Status requested");
                        let _ = serial.write_packet(b"System Armed\n").await;

                    }
                    _ => defmt::info!("Serial: Unknown command"),
                }
            }
        }

        last_pir = pir_now;
        last_vibration = vib_now;
        last_button = button_now;

        Timer::after(Duration::from_millis(60)).await;
    }
}

