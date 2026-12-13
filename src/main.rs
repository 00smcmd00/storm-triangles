#![no_std]
#![no_main]

use core::f32::consts::PI;

use embassy_executor::Spawner;
use embassy_rp::{
    bind_interrupts, i2c,
    i2c::{Config as I2cConfig, I2c},
    peripherals::I2C0,
};
use embassy_time::Timer;
use embedded_graphics::{
    pixelcolor::BinaryColor,
    prelude::{Point, *},
    primitives::{PrimitiveStyle, Triangle},
};
use libm::{cosf, sinf};
use panic_probe as _;
use ssd1306::{I2CDisplayInterface, Ssd1306Async, prelude::*};

const TWO_PI: f32 = 2.0 * PI;
const ANGLE_120: f32 = 2.0 * PI / 3.0;
const ANGLE_240: f32 = 4.0 * PI / 3.0;

struct LeafTriangle {
    // Home position (unevenly distributed across the screen)
    home_x: f32,
    home_y: f32,
    // Current coordinates
    x: f32,
    y: f32,
    // Orbital parameters in the vortex
    orbit_radius: f32,
    orbit_angle: f32,
    orbit_speed: f32,
    // Size and pulsing
    base_radius: f32,
    pulse: f32,
    pulse_speed: f32,
    // Intrinsic 3D rotation of the triangle
    spin: f32,
    spin_speed: f32,
    tilt_x: f32,
    tilt_x_speed: f32,
    tilt_y: f32,
    tilt_y_speed: f32,
}

impl LeafTriangle {
    #[inline(always)]
    fn wrap(val: &mut f32) {
        if *val >= TWO_PI {
            *val -= TWO_PI;
        } else if *val < 0.0 {
            *val += TWO_PI;
        }
    }

    #[inline(always)]
    fn update(&mut self, vortex_x: f32, vortex_y: f32, vortex_strength: f32) {
        let speed_boost = 1.0 + 1.8 * vortex_strength;

        self.spin += self.spin_speed * speed_boost;
        Self::wrap(&mut self.spin);

        self.tilt_x += self.tilt_x_speed * speed_boost;
        Self::wrap(&mut self.tilt_x);

        self.tilt_y += self.tilt_y_speed * speed_boost;
        Self::wrap(&mut self.tilt_y);

        self.pulse += self.pulse_speed;
        Self::wrap(&mut self.pulse);

        self.orbit_angle += self.orbit_speed * (0.4 + 1.6 * vortex_strength);
        Self::wrap(&mut self.orbit_angle);

        let swirl_x = vortex_x + self.orbit_radius * 1.35 * cosf(self.orbit_angle);
        let swirl_y = vortex_y + self.orbit_radius * 0.85 * sinf(self.orbit_angle);

        let target_x = self.home_x + (swirl_x - self.home_x) * vortex_strength;
        let target_y = self.home_y + (swirl_y - self.home_y) * vortex_strength;

        self.x += (target_x - self.x) * 0.14;
        self.y += (target_y - self.y) * 0.14;
    }

    #[inline(always)]
    fn draw<D>(&self, display: &mut D, style: PrimitiveStyle<BinaryColor>)
    where
        D: DrawTarget<Color = BinaryColor>,
        D::Error: core::fmt::Debug,
    {
        let r = self.base_radius + 1.6 * sinf(self.pulse);

        let (sx, cx_t) = (sinf(self.tilt_x), cosf(self.tilt_x));
        let (sy, cy_t) = (sinf(self.tilt_y), cosf(self.tilt_y));

        let angles = [self.spin, self.spin + ANGLE_120, self.spin + ANGLE_240];
        let mut pts = [Point::zero(); 3];

        for (i, &a) in angles.iter().enumerate() {
            let x0 = r * cosf(a);
            let y0 = r * sinf(a);

            let y1 = y0 * cx_t;
            let z1 = y0 * sx;
            let x2 = x0 * cy_t + z1 * sy;

            pts[i] = Point::new((self.x + x2) as i32, (self.y + y1) as i32);
        }

        Triangle::new(pts[0], pts[1], pts[2])
            .into_styled(style)
            .draw(display)
            .unwrap();
    }
}

#[embassy_executor::main]
async fn main(_spawner: Spawner) {
    let p = embassy_rp::init(Default::default());

    bind_interrupts!(struct Irqs {
        I2C0_IRQ => i2c::InterruptHandler<I2C0>;
    });

    let sda = p.PIN_16;
    let scl = p.PIN_17;

    let mut i2c_config = I2cConfig::default();
    i2c_config.frequency = 400_000;

    let i2c_bus = I2c::new_async(p.I2C0, scl, sda, Irqs, i2c_config);
    let i2c_interface = I2CDisplayInterface::new(i2c_bus);

    let mut display = Ssd1306Async::new(i2c_interface, DisplaySize128x64, DisplayRotation::Rotate0)
        .into_buffered_graphics_mode();

    display.init().await.unwrap();

    let stroke_style = PrimitiveStyle::with_stroke(BinaryColor::On, 1);

    // 11 unevenly scattered triangles (including a small one in the center)
    let mut leaves = [
        LeafTriangle {
            home_x: 14.0,
            home_y: 12.0,
            x: 14.0,
            y: 12.0,
            orbit_radius: 10.0,
            orbit_angle: 0.2,
            orbit_speed: 0.16,
            base_radius: 5.5,
            pulse: 0.1,
            pulse_speed: 0.08,
            spin: 0.0,
            spin_speed: 0.18,
            tilt_x: 0.2,
            tilt_x_speed: 0.11,
            tilt_y: 0.0,
            tilt_y_speed: 0.09,
        },
        LeafTriangle {
            home_x: 39.0,
            home_y: 9.0,
            x: 39.0,
            y: 9.0,
            orbit_radius: 18.0,
            orbit_angle: 1.1,
            orbit_speed: 0.13,
            base_radius: 7.5,
            pulse: 1.4,
            pulse_speed: 0.06,
            spin: 1.2,
            spin_speed: -0.15,
            tilt_x: 0.0,
            tilt_x_speed: 0.14,
            tilt_y: 0.5,
            tilt_y_speed: -0.07,
        },
        LeafTriangle {
            home_x: 82.0,
            home_y: 14.0,
            x: 82.0,
            y: 14.0,
            orbit_radius: 14.0,
            orbit_angle: 2.3,
            orbit_speed: 0.15,
            base_radius: 4.8,
            pulse: 2.7,
            pulse_speed: 0.10,
            spin: 2.1,
            spin_speed: 0.22,
            tilt_x: 0.6,
            tilt_x_speed: -0.13,
            tilt_y: 0.1,
            tilt_y_speed: 0.12,
        },
        LeafTriangle {
            home_x: 115.0,
            home_y: 11.0,
            x: 115.0,
            y: 11.0,
            orbit_radius: 24.0,
            orbit_angle: 3.0,
            orbit_speed: 0.11,
            base_radius: 6.8,
            pulse: 0.8,
            pulse_speed: 0.07,
            spin: 0.5,
            spin_speed: -0.20,
            tilt_x: 0.1,
            tilt_x_speed: 0.09,
            tilt_y: 0.3,
            tilt_y_speed: 0.15,
        },
        LeafTriangle {
            home_x: 23.0,
            home_y: 34.0,
            x: 23.0,
            y: 34.0,
            orbit_radius: 22.0,
            orbit_angle: 4.1,
            orbit_speed: 0.12,
            base_radius: 8.2,
            pulse: 3.5,
            pulse_speed: 0.05,
            spin: 3.0,
            spin_speed: 0.14,
            tilt_x: 0.4,
            tilt_x_speed: 0.12,
            tilt_y: 0.2,
            tilt_y_speed: -0.10,
        },
        // Small triangle in the central area
        LeafTriangle {
            home_x: 61.0,
            home_y: 30.0,
            x: 61.0,
            y: 30.0,
            orbit_radius: 5.0,
            orbit_angle: 2.8,
            orbit_speed: 0.21,
            base_radius: 4.2,
            pulse: 1.1,
            pulse_speed: 0.10,
            spin: 1.5,
            spin_speed: 0.25,
            tilt_x: 0.2,
            tilt_x_speed: 0.17,
            tilt_y: 0.3,
            tilt_y_speed: -0.14,
        },
        LeafTriangle {
            home_x: 96.0,
            home_y: 31.0,
            x: 96.0,
            y: 31.0,
            orbit_radius: 16.0,
            orbit_angle: 5.0,
            orbit_speed: 0.14,
            base_radius: 5.0,
            pulse: 4.2,
            pulse_speed: 0.09,
            spin: 1.8,
            spin_speed: -0.24,
            tilt_x: 0.3,
            tilt_x_speed: -0.15,
            tilt_y: 0.0,
            tilt_y_speed: 0.13,
        },
        LeafTriangle {
            home_x: 11.0,
            home_y: 53.0,
            x: 11.0,
            y: 53.0,
            orbit_radius: 26.0,
            orbit_angle: 0.9,
            orbit_speed: 0.10,
            base_radius: 6.2,
            pulse: 5.1,
            pulse_speed: 0.08,
            spin: 2.6,
            spin_speed: 0.19,
            tilt_x: 0.0,
            tilt_x_speed: 0.16,
            tilt_y: 0.4,
            tilt_y_speed: 0.08,
        },
        LeafTriangle {
            home_x: 48.0,
            home_y: 55.0,
            x: 48.0,
            y: 55.0,
            orbit_radius: 12.0,
            orbit_angle: 3.7,
            orbit_speed: 0.17,
            base_radius: 4.5,
            pulse: 1.9,
            pulse_speed: 0.11,
            spin: 0.7,
            spin_speed: -0.21,
            tilt_x: 0.5,
            tilt_x_speed: 0.10,
            tilt_y: 0.2,
            tilt_y_speed: -0.14,
        },
        LeafTriangle {
            home_x: 77.0,
            home_y: 49.0,
            x: 77.0,
            y: 49.0,
            orbit_radius: 20.0,
            orbit_angle: 1.8,
            orbit_speed: 0.13,
            base_radius: 7.8,
            pulse: 2.3,
            pulse_speed: 0.06,
            spin: 4.1,
            spin_speed: 0.16,
            tilt_x: 0.2,
            tilt_x_speed: -0.11,
            tilt_y: 0.6,
            tilt_y_speed: 0.11,
        },
        LeafTriangle {
            home_x: 113.0,
            home_y: 52.0,
            x: 113.0,
            y: 52.0,
            orbit_radius: 8.0,
            orbit_angle: 5.8,
            orbit_speed: 0.18,
            base_radius: 5.8,
            pulse: 3.9,
            pulse_speed: 0.09,
            spin: 5.0,
            spin_speed: -0.17,
            tilt_x: 0.3,
            tilt_x_speed: 0.13,
            tilt_y: 0.1,
            tilt_y_speed: -0.12,
        },
    ];

    let mut storm_phase = 0.0_f32;
    let mut drift_phase = 0.0_f32;

    loop {
        display.clear(BinaryColor::Off).unwrap();

        let raw_wave = 0.5 * (1.0 - cosf(storm_phase));
        let vortex_strength = raw_wave * raw_wave;

        let vortex_x = 64.0 + 26.0 * sinf(drift_phase);
        let vortex_y = 32.0 + 10.0 * cosf(drift_phase * 1.3);

        for leaf in &mut leaves {
            leaf.update(vortex_x, vortex_y, vortex_strength);
            leaf.draw(&mut display, stroke_style);
        }

        display.flush().await.unwrap();

        storm_phase += 0.025;
        LeafTriangle::wrap(&mut storm_phase);
        drift_phase += 0.035;
        LeafTriangle::wrap(&mut drift_phase);
        Timer::after_millis(5).await;
    }
}
