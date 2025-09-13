[![Review Assignment Due Date](https://classroom.github.com/assets/deadline-readme-button-22041afd0340ce965d47ae6ef1cefeee28c7c493a6346c4f15d667ab976d596c.svg)](https://classroom.github.com/a/eG_xYHDU)

# Real-Time Intrusion Detection with Access Management

## Project Description

This project is a real-time embedded access control system built with the Raspberry Pi Pico and Rust’s Embassy async framework. It integrates motion and vibration sensors, a push-button interface, and a servo motor to detect presence, manage visitor access, and respond to potential intrusions. The firmware runs in a no_std environment and uses cooperative multitasking, interrupt-driven USB communication, and precise timing control for responsive, deterministic behavior.

A custom-built web interface allows users to interact remotely via serial commands—unlocking doors, denying access, or triggering emergency alerts—all while maintaining a timestamped log of events. Designed for offline security and full user control, this system blends modern embedded programming with intuitive web-based management.

## Requirements

### Hardware

- Raspberry Pi Pico W – main microcontroller running the Rust firmware
- Raspberry Pi Pico (non-W) – used for debugging and USB serial communication
- HC-SR505 PIR Motion Sensor – detects movement near the entryway
- SW-420 Vibration Sensor – detects physical disturbances like knocks or tampering
- SG-90 Servo Motor – actuates the locking mechanism
- Active Buzzer – emits sound alerts during denied access or intrusion events
- LEDs (Red, Green, Blue) – provide visual feedback for system status and alerts
- Push Button – allows visitors to manually request access
- Resistors – protect GPIO pins and regulate current for LEDs and sensors
- Breadboard and Jumper Wires – used for prototyping and connecting components 

### Simplified Wiring Scheme

PIR Motion Sensor → GPIO Pin 15
Signal → GP15
VCC → 3.3V
GND → GND

Vibration Sensor (SW-420) → GPIO Pin 14
Signal → GP14
VCC → 3.3V
GND → GND

Push Button → GPIO Pin 20
One leg → GP20
Other leg → GND

Pull-up resistor enabled in firmware

Green LED → GPIO Pin 16
Red LED → GPIO Pin 17
Blue LED → GPIO Pin 19

Buzzer → GPIO Pin 18

Servo Motor (SG-90) → GPIO Pin 21
Signal → GP21
VCC → 5V
GND → GND


### Software

The system is built using Rust and the Embassy asynchronous framework, running in a no_std environment optimized for bare-metal microcontroller development. It uses cooperative multitasking to manage real-time tasks like sensor polling, servo control, and USB communication without blocking the system.

1. **embassy-executor**  
   *Description:* Provides an async task executor tailored for embedded systems.  
   *Usage:* Powers the #[embassy_executor::main] macro, enabling concurrent task scheduling and asynchronous execution of the firmware logic.

2. **embassy-rp**  
   *Description:* Hardware Abstraction Layer (HAL) for the RP2040 microcontroller, optimized for Embassy.  
   *Usage:*  
   - `gpio`: Interfaces with sensors (PIR, vibration) and actuators (LEDs, buzzer).
   - `pwm`: Drives the servo motor for locking/unlocking.  

3. **embassy-time**  
   *Description:* Provides timing utilities for async embedded applications.  
   *Usage:* Used for non-blocking delays (Timer::after(...)) to pace events such as servo movement, alert signaling, and input debouncing.

4. **defmt**  
   *Description:* Lightweight logging framework for embedded Rust with minimal overhead. 
   *Usage:* Logs system events (info!, warn!) such as sensor triggers, visitor decisions, and command execution for debugging and traceability.

5. **defmt-rtt**  
   *Description:* Transports defmt logs over Real-Time Transfer (RTT).  
   *Usage:* Enables live debugging by streaming logs to the host during development.

6. **panic-probe**  
   *Description:* Panic handler that integrates with defmt for clean error reporting.  
   *Usage:* Captures and displays panic messages during runtime failures, aiding in diagnostics.

7. **embedded-hal**  
   *Description:* Defines standardized traits for embedded hardware interfaces (e.g., I2C, PWM, GPIO).  
   *Usage:* Provides a unified abstraction layer for controlling hardware peripherals like the servo motor (via PWM), reading sensor inputs (motion, vibration, button), and managing GPIO-based outputs (LEDs, buzzer). It ensures portability and compatibility across embedded platforms without relying on device-specific code.

8. **embassy-usb**
   *Description:* Provides USB device support for embedded systems using Embassy.
   *Usage:* Implements the CDC-ACM class for USB serial communication between the embedded system and the web interface.

9. **static-cell**
   *Description:* Enables safe, static allocation of resources in embedded environments.
   *Usage:* Used to initialize and store USB descriptors and serial state without dynamic memory allocation.




